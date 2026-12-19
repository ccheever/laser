# LLP 0049.017.012.000, Four word registers at the cut — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent assessment of the implementation and results. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/quadresult232.txt, SHA-256 1eab802a41bb2e604e0ea74e609aded750c6712a9ea9310b9869e6f942958cbc

**Assessment:**
- **Keep** the general rules: physical-value header induction, sample-free equality before substitution, `SpanOK` extent guards, whole-register S/Q/V clobbers, and per-operation concrete negative controls.
- **Revise** authoring ergonomics: split combined refusal diagnostics and add shared proof expressions (DAGs) so authors need not carry four index vectors to stay under the 256-node budget.
- **Withdraw** any general recommendation for `ramp` or `peeled`: at 4096/8M words, `ramp`, `peeled`, `duo`, `iterator`, and `intrinsic16` tie (~1.00x); at n=1–257, `ramp` trails `iterator` (1.01–2.41x), and `peeled` still trails at n=1,3,8 (1.33–2.00x).

**Rust comparison challenge:**
No shipping Rust counterpart exists; measurements are single-machine (M5 Ultra) `#[inline(never)]` C-ABI microbenchmarks. LLVM already compiles `iterator_read` to 16-word post-index `ldp` loops plus a 4-word vector tail, beating `ramp` on short inputs and matching it on hot/streaming ones. `chain ramp` beats `iterator` (0.75–0.90x at n=16–257) and `fused` (0.85–0.95x) via K's `stride_integrate` writer, not its reader (`ramp/same` is 1.00–1.06x).

**Remaining limits:**
Unverified runtime binding, scalar-only writes, 256-node expression cap, `Signal`'s initial register-`SUB` miss, and the 45s kernel timeout on stale-plan refutation.

**Next step to beat Rust:**
Support **verified cross-entry fusion** (eliminating two-pass traffic and ABI overhead) alongside **post-index loads and shared proof expressions** to cut short-input setup while preserving all current guarantees.
