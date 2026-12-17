# LLP 0049.012.009, Linked iterations — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/linkedcode130.txt, SHA-256 13151d8eb64ad2cee242611c15bc450a15926b8e2fa70a01d9e0fa92cb9e3f11

**Correctness, Omissions, and Claims**
- **Unchecked target binding:** `native.rs` populates `evidence` from `query` (silently overwriting on multiple matches), while `fold.rs` emits `Fold.folded` for `schedule.root`. Nothing in the diff ensures both name the same symbol.
- **Split-accumulator bug (`linked.lean:250`):** `relates` requires single-bit `rows` whenever `c.split` is set, rejecting valid partial splits where accumulators < width (e.g., `8+4`).
- **Platform/Mach-O omissions:** `prove_asm.rs:155` checks `target_os = "macos"` without `target_arch = "aarch64"` (though `image.rs` checks `CPU_TYPE_ARM64`). `image.rs` silently truncates `component.first() / 4` and rejects non-external symbols (`sym[4] != 0x0f`).
- **Proof gap:** `Fold.checked` is a trusted interpreter (`checker_soundness_proved: false`); no theorem links `Image.Checked` to `Fold.sum`, and `combine` assumes `u64` wrapping addition commutes/associates.
- **Arithmetic/registers:** Triangle `bounds`, `u32` `fits`, `X1` `.low` tracking (blocking upper-bit leaks through `mov x9, x1`), `d < 18`, and `vWrites < 256` are sound for this subset, but brittle to 32-bit `mov w` or `b.ne`.

**Tests**
1. Mismatched `--require-loop-words` vs `--unroll-loop` targets.
2. Partial split `8+4`.
3. Operand-only mutations (fixed packets): swap `cinc`/`add` partials, change `uxtw #3` to `#2`, drop tail `cmp`, use `b.ne` after `tst`.
4. Lengths `0`, `4*(w-1)`, `4*w`, `2^32-4`, and unaligned `2^32-1` with nonzero upper `X1`.

**Rust Comparisons & Speed**
Matched Rust constrained to a 4-word packet boundary masks K's per-row tax; shipping/tuned Rust auto-vectorizes across rows and folds addressing. K's disassemblies pay three avoidable costs: per-row `add/sub x0` (fixed `[x0]` base), per-row `uaddlv`+`umov` SIMD-to-GPR crossings, and dual counters (`w10`+`w11`, two `cmp`+`b.hi` per loop).

To beat Rust with equal guarantees: verify multi-row NEON packets accumulating `cnt`/`cmeq` in vector lanes before one group `uaddlv`+`umov`, permit `[base, #imm]`/post-index loads in packet matching, and use one induction counter.
