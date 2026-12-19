# LLP 0049.017.011, four-input writers, code review — Neon

**Family:** Neon
**Provider/runtime:** Google google/gemini-4-neon via OpenRouter
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent code review of the same implementation and results of the four-input trial.
**Input:** Laser-Ibex3.M7rKdG/panel/blocks202.txt, SHA-256 09b89982ba7206f1cb56d6baa1055b3b3ebe1e58ec1bf6648f3bab75e57da6e0

### Proof, Controls, and Method
- **Proof & negative controls**: `Four.lean` and `ElmFeedMachine.lean` cleanly separate the private cache invariant (`cached`, `running`) from the shared prefix/termination runner; `ElmFeedMachine.log` and `Controls.log` show only standard axioms (`propext`, `Classical.choice`, `Quot.sound`). The four negative controls (`skipped`, `skippedAgain`, `stale`, `staleAgain`) are rejected by the linked image and verified in Lean.
- **Experimental method**: `positions.py` confirms the ten comparator symbols are byte-identical at fixed addresses across all four images, and `paired.py` balances front/back order. However, `x6`/`x7` still confound register choice with procedure order, and only `previous` K is compared at identical addresses.

### Challenging the Rust Comparisons
1. **`Four` vs. `Ordered` is a degenerate sensitivity test**: Disassembly of `_four_feed` (`100004310`–`1000043b8`) and `_ordered_feed` (`100005124`–`1000051cc`) is instruction-for-instruction identical in the hot loop. LLVM emitted four separate scalar `ldr`s and four separate `str`s in both, and failed to elide the overwritten store on double-cancellation even without `volatile`. Thus `Four` under-represents optimized Rust (missing `ldp`/`stp` and SIMD), making K's 0.77–0.98 ratios against `Four` largely an artifact of poor Rust codegen rather than K's model.
2. **`Tuned` (Gale) already beats or ties K on 3 of 4 families at 4,096**: K is slower than `Tuned` on `append` (1.011–1.059 write-only) and `mixed` (1.014–1.022), and tied on `capacity` (1.000–1.015). `Tuned` only loses on `cancelling pairs` (0.560–0.682) because its fallback executes four scalar `step!` expansions.
3. **Small-input and `mixed` regressions**: At `n=17` integrated (`eval.log`), K loses to all Rust variants (ratios 1.02–1.25) due to three non-inlined call boundaries (`settle` → `charge`/`revisit` → `feed` + `fare`), whereas Rust inlines `feed` + `fare`. On `mixed`, four-input K regresses ~4% vs. two-input K (1.039–1.046).

### How K Could Beat Optimized Rust With the Same Guarantees
- **128-bit store on 4-append**: Replace the two `stp w` pairs with a single 128-bit SIMD store (`str q` / `vst1q`) to match `gale.rs` while preserving the exact ordered-edit prefix.
- **Stop discarding loaded words on `pop` and use `ccmp`**: `pop` currently throws away `second`, `third`, `fourth` and re-fetches from `batch`; consuming or shifting the already-loaded registers—and fusing `cmp` pairs with `ccmp`—directly targets the `mixed` regression.
- **Inline `feed` + `fare` in `settle`**: Eliminating the intermediate call frames under the same proof contract removes the `n=17` overhead.
