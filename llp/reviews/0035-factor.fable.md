# LLP 0035 graph cost attribution — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable (claude-fable-5-2), high effort, subscription and no tools
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the matched graph measurements, Rust controls, source excerpts and proposed work counters before the queue timing results. Dispositions are in LLP 0035.002.
**Input:** Laser-Graph-Costs.9iQdAF/panel/factor.txt, SHA-256 07ef977fe478736f90d6b7cac11efde1c66717dcd257021d16fb633288e92abb

**Direction:** run the proposed base-vs-rrr comparison first; the owner redesign and the inline diagnostic should not lead.

**Strongest challenge.** rrr is K's design transliterated into Rust, not optimized Rust, and it is itself resolved slower than base (+3.16 [+0.87, +5.26]). The best Rust here is base, where kkf is +5.56 [+3.73, +6.93]. kkf/ship looks close only because it borrows the hash/ThinLTO gain (base/ship −3.46), which Rust can take without K. Retained already fails against ship (+3.95 [+0.64, +7.53]).

Intervals spanning zero are not parity. The duplicate arm alone spans [−1.82, +2.51], so sub-2% effects are unresolved. One build per arm also confounds design with link layout, and round independence is assumed on a shared machine.

**How K could win.** Owner is the only resolved factor (+1.82 [+0.56, +2.54]). In `complete`, the front check and the `need` reservation appear to guarantee that every later `consume`/`enqueue` succeeds, yet each re-checks and branches to 5. Let the reservation yield a Lean-discharged witness, so the dominant two-row completion (6,408 of 7,255 on retained) becomes one unconditional head rotate. Safe Rust must keep those ring checks or use `unsafe`. The ceiling is roughly the owner share, so this alone cannot close the base gap.

**Next test.** Compare base and rrr at the fixed K hash with two independent rebuilds each, plus untimed per-completion counters (page work, ticket publications, callbacks, fanout). Then try one representation change in both rrr and K. Stop, leaving the port experimental, if any of these holds:
- Rebuilt rrr/base is not resolved above zero.
- The counters show no per-completion work difference.
- The change misses a 1% aggregate gain with interval below zero, or any layout resolves as a regression.

**Correctness.** `finish_fragment` maps status 5 (partial queue commit) to the same panic as a benign 0, and unlike `publish` it has no visible transfer guard. Unless the generated binding poisons the store, a caught unwind leaves a consumed head and a leaked space hold.

**Uncertainty.** I have not seen the binding, `enqueue`, or the truncated tail of `complete`. The witness gain is a hypothesis and may be under 1%. The ABI control suggests the K–rrr gap is mostly optimizer visibility, which the witness would not recover.
