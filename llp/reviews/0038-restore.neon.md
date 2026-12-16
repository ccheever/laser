# LLP 0038, Direct tokens and paid gaps — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the token and gap experiments, tests, proof limits and performance comparison. LLP 0038 records the outcomes.
**Input:** Laser-Restore.B7CNoo/panel/restore.txt, SHA-256 b57148070456c362a5f00e30b50217fab33883cf4c28612af3238f0f9e2809c4

**Verdict: Keep as experiments** (do not replace Rust yet). Both ports clear the experimental bar—byte-identical outputs, strong native and cancellation checks, negligible memory impact (+8 B on `lines`/`job`, still below shipping Rust), and major wins over prior K (-56% to -85% on targeted microbenchmarks). Strong parity is not yet met, so retain them as experiments and move on.

### 1. The "aligned Rust" comparison confounds ABI cost with codegen
Comparing separately-linked K objects against `aligned` Rust penalizes K (+2% to +11% on `tokens`, `restore`, and `lines`) because Rust inlines `special_classes` and `gap_window`, while K crosses an FFI boundary returning `Result<T, ()>`. The `thinnew` vs `lnew` (ThinLTO) data confirms this: LTO erases the deficit on `gap` (-1.1%/-1.7%), `sparse` (-1.1%/-1.3%), and `breakspaces` (+0.5%/-0.6% lines). Parity evaluations should center on ThinLTO, while investigating why `long` tokens (+24% vs shipping) and `churn` lines (+4.9% even with ThinLTO) still lag on SA/Thai slow paths.

### 2. Proofs are detached from the actual K/Rust semantics
`DirectTokens.mask` only proves `special_classes` returns a constant, not its equivalence to `resolve`. `GapWindow.agrees` verifies a *detached* Lean model (using `bv_decide` axioms) because CheckIr treats `gap_cell` as opaque, letting K code drift from the proof. Disjointness (`places & empty == 0`), 1-based class indexing (`raw as u32 + 1`), and bitfield decoding (`result >> 4`) remain unverified in Rust. Exhaustive native tests and the cancellation negative control mitigate risk but leave proof gaps.

### 3. Split ownership hurts ergonomics
Each optimization splits one algorithm across languages: Rust handles bitmask packing, `n >= 4` thresholding, `paid` accounting, and manual `u64` unpacking, while K runs the compressed transition. Coupling Rust to K's class ordering and packed layouts adds maintenance friction.

### 4. Faster K while preserving guarantees
- **Export pure constants and infallible `no_trap` ABIs**: Drop `Result` unwrapping and per-call overhead for `special_classes` and `gap_window`.
- **Standardize on ThinLTO (`thinnew`)** to eliminate cross-boundary call penalties.
- **Move hot loops into K**: Processing slices/UTF-8 directly inside `fuel`-bounded, `no_trap` K kernels avoids window marshaling and targets the 122 slow Thai resolver calls (`long`/`churn`).

### 5. Next compiler decisions: fix CheckIr and ABI, skip new syntax
Dropping style tables and resisting new syntax or automatic search is right. Prioritize: (1) transparent callees in CheckIr so Lean proves `gap_window` and `special_classes` directly against `gap_cell` and `resolve`; (2) typed, infallible ABI returns to remove manual bit-packing; and (3) profiling the residual ThinLTO `churn`/`long` gap.
