# LLP 0049.017.011, four-input writers, final order, code review — Neon

**Family:** Neon
**Provider/runtime:** Google google/gemini-4-neon via OpenRouter
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent code review of the same implementation and results of the revised timing order only.
**Input:** Laser-Ibex3.M7rKdG/panel/order204.txt, SHA-256 c7b329bd3cbd4d95e3715e2e7cc905c81c70d11d577348681a787e5ff404e479

**Balanced-order check.** `orders()` implements a valid 8-arm Williams design: `(0,1,7,2,6,3,5,4)` covers all seven nonzero differences mod 8, so three shifted groups across the 24 crossover pairs place every arm in each slot three times and balance all 56 directed neighbor pairs three times per task. `paired.c` and `verify_order()` index the same `(turn, task)` slices, and the prose summary table matches the new 4,096-input report ranges across all four images.

**Decision & residual limits.** Nothing here invalidates the balanced-order claim or the scoped decision to keep a reusable proof and workload-specific experiment with no production or broad parity claim. Residual limits remain as noted: cross-task/longer-history carryover is uncontrolled, `x6`/`x7` still confound register choice with procedure order, Rust comparators are within-image only, shipping Rust is unassessed, and K still trails on `mixed`, `n=17` integrated `pairs`/`mixed`, and `four` on 4,096 `pairs`.
