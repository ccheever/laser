# LLP 0049.017.010.001, Typed edit equations — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/typedcode175.txt, SHA-256 205c1d26962cdf064c0c2433eb8dd85d35dc07371e381c6ee9d31f737cf42560

### Correctness Concerns & Fixes

1. **`site.target` is dead at runtime, hiding a silent proof alias (`EditProduct.lean`, `Contract.lean`)**
   `invoke` only records `site.ordinal` and ignores `site.target`. As a result, `Contract.reuse` proves a theorem about `Stage.closed1` (`show.first` calling `plate.stage`) by directly applying `observer`, which is proved for `Quoted.open1` (`observe.last_pc` calling `decode.decode_pcs`). This only typechecks because both functions happen to have identical local IDs and field indices; `Stage.name*`, `Stage.shape*`, and `Stage.site1_0` are never pinned in `Contract.lean`.
   *Fix:* Record `site.target` in `Event.returned` (or explicitly pin `Stage`'s schema) so distinct call targets cannot be silently equated by definitional equality.

2. **Missing provider `fail_sum` check in `imported_parameters` (`forward.rs`)**
   `imported_parameters` rejects `import.facets.fail_sum.is_some()` but does not check `f.facets.fail_sum.is_some()`. `edit::mode` catches this for `query edit`, but `imported_scalar_product` and `imported_target` are shared helpers and could otherwise bind a fallible provider.
   *Fix:* Add `f.facets.fail_sum.is_some()` to the rejection condition in `imported_parameters`.

3. **Incomplete record metadata in `edit::shape` (`edit.rs`)**
   `imported_scalar_product` checks `layout_kind` and per-field `size`/`align`, whereas `edit::shape` omits them. Two records with different layout kinds can therefore export identical `Shape` terms.
   *Fix:* Either reject non-explicit `layout_kind` in `shape` or include `layout_kind` and field `size`/`align` in `Shape`.

### Challenge to the Rust Comparison

On an apples-to-apples basis, Rust wins across all four workloads: K's fused, wrapping-add `advancing_last` is **9–14% slower** than Rust's matching `limited` / `limit_abi` (`advancing/limited`: `1.101–1.141`; `advancing/limit_abi`: `1.092–1.124`), and `bounded_last` is **17–25% slower**. `advancing` only beats `direct` and `guard` because those use the 512-byte table and an in-loop capacity check—an algorithmic difference, not a compiler win. Keep Rust in production.
