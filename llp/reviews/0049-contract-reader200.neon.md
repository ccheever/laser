# LLP 0049.017.011, SIMD reader, code review — Neon

**Family:** Neon
**Provider/runtime:** Google google/gemini-4-neon via OpenRouter
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent code review of the same implementation and results before revisions.
**Input:** Laser-Ibex3.M7rKdG/panel/reader200.txt, SHA-256 7676b89a8331c3b998a766dd1fc73e4cdd6fb8b36c253d4af0475adba9974979

**Verdict**
No concrete soundness flaw blocks the Lean proofs (`ElmFare.log`, `Final.lean`, `Controls.lean` check with standard axioms and no `sorryAx`) or the placement control (`positions.py` verifies identical non-reader words and addresses across `front`/`back`). However, substantive methodological issues limit the time comparisons.

**Substantive Issues & Remedies**
1. **Position-dependent timing swing**: The placement control itself exposes an ~8% layout effect on `x7` `4096 pairs` (`linked/previous` flips from `1.083` in `front` to `0.923` in `back`). *Remedy*: Report position-paired or pooled intervals across `front`/`back` rather than single-image ratios.
2. **Biased `portable` reader wrapper (`vector/time.c`)**: `regular()` wraps `k_fare` in an extra non-inlined function call, penalizing `portable` at small `n` (`0..33`) relative to direct `elm_fare`/`gale_fare` pointers. *Remedy*: Invoke `k_fare` directly via matching ABI or apply the same wrapper to all arms.
3. **Fragile caller patching (`wrap/build.sh`)**: `sed 's/,nzcv/,v0,v1,v2,v3,v4,v7,nzcv/'` relies on exact textual formatting. *Remedy*: Assert the expected line-level diff on each generated `.lsrm` file.

**Challenging the Rust Comparisons**
- **No shipping Rust**: `gale.rs` is a benchmark-only `no_std` crate using `unsafe` raw pointers, not a shipping Rust baseline.
- **Unequal guarantees**: `tuned_settle` (`gale::feed`) skips overwritten stores on its two-pair fast path; `compare.c` checks only final memory, not the ordered-edit trace K proves.
- **Confounded call boundaries**: Both Rust arms inline writer and reader (0–16B stack), whereas `elm_settle` pays two `bl` calls, a tail call, and a 48B+16B `Receipt` stack spill/reload per visit.

**How K Could Beat Rust with the Same Guarantees**
1. **Replace `tbl` with `movi` + `and` in `fare.lsrm`**: Building the `tbl` mask takes 10 instructions before the `n < 16` branch, causing K to lose to `gale_fare` at `n = 15, 31` (`1.27x`, `1.08x`). A single `movi v7.4s, #255` with `and.16b` eliminates 9 setup instructions while keeping the same proof structure.
2. **Vectorize `feed`/`refill` appends**: Most of `tuned_settle`’s `1.88x–2.02x` lead on `append`/`capacity` comes from 4-wide NEON appends. A proven 4-wide NEON append fast path in K can match that throughput while preserving ordered-store semantics.
3. **Register-return `Receipt`**: Returning `(packet, price)` in registers between `charge`/`revisit` and `settle` removes the 64B stack round-trip that penalizes small visits (`n = 17`).
