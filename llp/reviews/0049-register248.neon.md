# LLP 0049.017.013, Checking callers — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/register248.txt, SHA-256 eed6f8bb2ef5e1e65a81a46c7b05d8c53b5381a8bbb4c0ac50078cdfcdd7aee5

**Blockers & Missing Controls**
1. **Unproved schedule gap:** The 239-instruction `whole.lsrm` remains unproved and unselectable (`access_bounds`, `termination`, `equivalence` pending), with `Rounded` pointers carrying unproved `alignment_slack`. Additionally, `Op::Arith` does not handle `Rounded`, blocking pointer arithmetic after alignment-down outside post-index `Mem`.
2. **Untested taint boundaries:** `flow.rs` adds `AlignmentBits`, `Residue`, and `Rounded`, but lacks negative tests proving `AlignmentBits`/`Residue` cannot leak into stores, `Data`, or `Out`, or that `bias > lo` is rejected end-to-end.

**Rust Comparison & How K Beats Rust**
Comparing K against `matched.rs` where LLVM fails to emit indexed `mla` only measures an LLVM codegen miss, not a Rust ceiling—shipping Rust already links `expert.s` via `global_asm!`. Under *equal safety guarantees* (no unverified `unsafe`), K can beat Rust by discharging the pending proofs for the full 239-instruction schedule (alignment peel, overlapping tail, delayed stores) rather than stopping at the 20-word ordinary loop.

**Keep vs. Withdraw**
- **Keep:** Biased counter normalization (`counter`, `threshold_ok`), `Quad.accumulate`/`E.product` with `gain` non-scan coverage, and `decode.rs` UBFM/writeback fixes.
- **Withdraw:** Any speedup claim over Rust based on LLVM's missed `mla` in `matched.rs`, and any framing of unproved word-identity as qualification progress.

**Concrete Tests**
- Negative `flow.rs` tests: `Residue` to store/result, `AlignmentBits` to `Data`, `Rounded` in `Op::Arith`.
- End-to-end rejection of `remaining w1+9 in 8..` (`bias > lo`).
