# LLP 0049.016.002, Transfer trial code — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/transfer142.txt, SHA-256 fb08046db9b19dea8506e943d8927b45577c0f7149db79d6f964fc624703b021

**Empirical Correctness and Scope**
- **Run interference:** `handoff` (overlapped with the compiler suite) and `repeat` (identical binaries) diverge sharply: at `n=262144`, `hand/base` shifts from ~0.95 to ~0.86; at `n=32 first`, `safe/base` drops from `1.1021` to `0.9892`. Exclude `handoff` from quantitative claims. `double` also shows higher absolute latencies across shared arms, so only within-run paired ratios are valid.
- **Restore cost:** `restore/base` and `edit/base` fail the RFC’s `>1.02` lower-bound rule across sizes. At `n=32`, `fused/base` (7 words *with* restore) flips from `0.9634` (`first`) to `1.0274` (`last`), demonstrating layout sensitivity rather than isolated `mov.16b` cost. Dropping a move-prohibition rule is empirically justified.
- **`quad` scope:** `quad` is post-hoc (not blind). Its paired gain over `base` (~17–24% at 32 words, ~8% at 262144) holds within `double`, and rightly claims no parity with `hand` or `twice` (11 vs. 8 insns/2 pairs from separate pointer adds and unfused `sub`/`cmp`).

**Implementation Issues and Misleading Comparisons**
- **Rust `controls.rs`:** In `simd_apply`, `.skip(i)` on `Zip` makes LLVM emit a 48-instruction remainder block with 8 wasted instructions even when `n % 8 == 0`, and its SIMD loop reuses `q2` serially. In `safe_apply`, `u64` bit-splitting blocks `add.4s`, yielding a 26-instruction `add.2d`/`bif.16b` loop. Comparing K against these misrepresents idiomatic Rust.
- **Control asymmetry:** `hand.s` uses `.p2align 5` (only 2 mod-64 placements vs. 4 for K/Rust), and `repeat` reuses `base_apply`’s exact address (measuring temporal drift, not placement variance).
- **Verification gaps:** `transfer.py` does not test the RFC’s clear/runtime-call rows, detects restores via a fragile `"mov.16b"` substring check, and omits `quad` from `sibling`/`redirected` checks while leaving `quad`’s scalar tail unchecked.

**Concrete Improvements**
1. In `controls.rs`, slice `&xs[i..]`/`&mut ys[i..]` instead of `.skip(i)`, pipeline independent vector registers in `simd_apply`, and add a `u32`-lane safe Rust control so LLVM can lower to `add.4s`.
2. Match alignment treatment between `hand.s` and other arms, and add a separately linked `base` copy to bound placement noise.
3. Exclude `handoff` from quantitative summaries; rerun the 11-arm matrix once under idle, thermally settled conditions.
4. Generalize `inspect()` beyond `"mov.16b"` (checking loop-carried vector copies/clobbers) and run `quad` through `sibling`/`redirected` checks.
