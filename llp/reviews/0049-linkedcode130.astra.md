# LLP 0049.012.009, Linked iterations — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/linkedcode130.txt, SHA-256 13151d8eb64ad2cee242611c15bc450a15926b8e2fa70a01d9e0fa92cb9e3f11

**Independent review — no ratification**

- **High — Arithmetic specification.** `Fold.packet` establishes successful singleton evaluation. `raw` defines its result using that same evaluation. Neither establishes that `zero` counts empty rows or `raw` computes population count. Add independent row specifications and prove both correspondences. The supplied arithmetic looks correct. The OR reduction peaks at 4,080, population count at 256, and the maximum population total is \(2^{38}-256\).
- **Medium — Register restrictions.** `update` accepts `MOV Xd,X18` as a copy of `.dead` when the destination is subsequently overwritten. This contradicts the promised rejection of unsupported register operands. Validate source registers explicitly, distinguishing architectural zero from unknown state.
- **Medium — Function coverage.** `image::entry` establishes an object-sized matching region. `walk` checks reachable paths only. An untaken conditional branch can have a positive destination beyond the function. Narrow the whole-function claim or independently validate instruction boundaries and all encoded destinations.
- **Proof boundary.** `Image.Checked` establishes checker acceptance. The correspondence between abstract packet transfers, concrete register effects, and `Fold.sum` remains trusted. The receipt correctly disclaims checker soundness.

**Tests.** Mutate the delayed `CINC` flags, population-count save in X11, saved length in X9, eight-way negative offset, and tail `UXTW` scaling. Exercise every residue around one and two groups, maximum aligned length, arbitrary X1 upper bits, and all malformed residues. Test mutations directly against replay so object mismatch cannot conceal checker omissions.

**Performance.** No Rust timing evidence appears here. Compare matched optimized Rust, independently tuned SIMD Rust, and shipping Rust on identical workloads, including integrated cost, paired uncertainty and memory. Identical instructions provide little basis for claiming a K advantage. For population count, accumulate up to 15 rows in byte lanes before widening (maximum 240), removing repeated horizontal reductions and scalar transfers. Prove lane bounds, exact reads and cleanup, then benchmark against Rust using the same optimization.
