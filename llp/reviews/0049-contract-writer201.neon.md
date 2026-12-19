# LLP 0049.017.011, paired writers, code review — Neon

**Family:** Neon
**Provider/runtime:** Google google/gemini-4-neon via OpenRouter
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent code review of the same implementation and results before revisions.
**Input:** Laser-Ibex3.M7rKdG/panel/writer201.txt, SHA-256 f19e135587a872ce70772c474e683850fd0a7a7526d24383bb738bfb15a9c069

### Material Flaws in Comparisons & Proof Boundaries

1. **Uncontrolled placement for Rust/Gold**: Only `previous` K is compared at a fixed address (`ratio_same`). All `gold`, `matched`, and `tuned` ratios are within-image at different addresses—leaving an uncontrolled placement/branch-aliasing effect (previously observed at ~8% on `x7`).
2. **Weak Rust baselines, yet K still trails**:
   - `matched.rs` is not a strong optimized/shipping Rust baseline: its scalar tail retains panic/bounds-check paths (`slice_index_fail`), `rustc` did not combine its stores into `stp` (contrary to the `matched.rs` comment), and it still emits the `x == y` store. Even so, K is **1.19x slower** on `4096 pairs`, **1.03–1.04x slower** on `4096 append/capacity`, and **1.03–1.28x slower** on `size=17` paired.
   - `tuned` (`gale.rs`) is also not a shipping Rust ceiling (it uses scalar `ccmp` chains), and comparing against it conflates three variables: 4-input NEON vectorization, relaxed semantics (skipping overwritten stores), and frameless inlining (`_tuned_settle` has no prologue/epilogue).
3. **Minor negative-control gap**: `controls.py` mutates `_elm_feed` (`skipped`), but does not run a corresponding negative check on `_elm_refill`.

### Concrete Harness Remedies

- **Control placement for competitors**: Permute link order or pad slots for Rust/Gold controls too, or report cross-position spread as an explicit uncertainty band.
- **Isolate contract vs. inlining vs. algorithm**: Add a 4-input Rust baseline that preserves all ordered writes, and a non-inlined Rust baseline to separate ABI call overhead from loop speed.
- **Test `_elm_refill` negatively**: Mirror the `skipped` mutation in `controls.py` for `refill.lsrm`.

### How K Could Beat Rust With the Same Ordered-Edit Guarantees

1. **Break the `cancel` dependency**: Replace `str w7,[x9],#4; sub x9,x9,#4` with plain `str w7,[x9]` (admitting non-writeback `STR W` in `ArmEdit`). The current post-index+undo creates a loop-carried `x9` hazard that explains K's ~19% deficit on `pairs`.
2. **Cache `top` and advance pointers**: Hold the live top in a register across iterations (avoiding `ldur w12,[x9,#-4]` every pair) and step the input pointer directly instead of recomputing `add x12,x0,x6,lsl #2`.
3. **4-input NEON `str q0` under `Prefix.extend`**: Extend `Pairs.lean` to 4 inputs. When `i+4 <= limit` and `q0 != top`, `q1 != q0`, `q2 != q1`, `q3 != q2`, a single 16-byte `str q0,[x9]` satisfies the exact ordered-edit trace while matching Gale's `append`/`capacity` throughput.
4. **Fuse `settle`/`charge`/`feed`/`fare`**: Eliminating the two-level `bl` and `stp x29,x30` frame setup removes K's `size=17` penalty against frameless `tuned_settle`.
5. **Use `and.16b` in `fare`**: Replacing the 8-instruction `tbl.16b` index setup with `movi` + `and.16b` (as `rustc` emits) cuts short/medium reader overhead.
