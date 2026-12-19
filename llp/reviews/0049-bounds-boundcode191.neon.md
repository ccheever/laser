# LLP 0049.015.001, Reusing checked extents across calls — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/boundcode191.txt, SHA-256 fc36cc1afed3d73c5c967710da034c6754d52df4e78d923738e25ba6f1c8767c

**Soundness & Regression Risks**
- **Fail-closed:** Soundness is preserved; the search is untrusted, locally verified by `FarkasCG::verify`, and independently checked by Lean.
- **Duplicate multipliers:** `candidate` can push premise indices already present in `mults`. `FarkasCG::verify` sums duplicates, but confirm the Lean checker also permits duplicate indices in `mults`.
- **Brittleness:** `h.coeffs.get(&x) != Some(&c)` requires an exact coefficient match, so scaled goals (e.g., `2 * len`) will still fail. Also, if `h.coeffs` ever holds a zero entry, `weight = 0` will silently fail `verify`.

**Cost**
- Worst-case work is bounded (`ATTEMPTS=64`, `PREMISES=256`, `MAX_PACK=32`) and only runs after ordinary search fails.
- However, cloning `mults` and calling `finish()` (which allocates two `BTreeMap`s in `verify`) on every matching row is unnecessary overhead when the RHS is too loose. A cheap scalar RHS check before calling `finish` would avoid wasted allocations.

**Test Coverage**
- `substitution.rs` unit tests are strong (variable permutations, reversed equalities, overflow, cancelled inputs).
- **Gap:** `inline_window_keeps_both_bounds_across_calls` only checks one site (`slice_take` or `call_requires`) per function. The attached `inline.lsrk` log shows `slice.tail` was also a residual; the test should assert full `bounds_eliminated` (or all sites per function) so regressions on `tail` or `read_u16_le` cannot slip through.
- Tests are still in progress; no green run is included.

**Rust Comparison**
- The Ibex3 data rightly withdraws any speed claim: the host optimizer already eliminated the two residual guards (archives are byte-identical at 5,752 bytes), and K remains 4–14% slower than Rust.
- Rust encodes this 2-byte extent directly in `&[u8; 2]` with zero proof search. This change is justified solely as an ergonomics fix so authors don't need a helper to satisfy `certify bounds_eliminated`.
