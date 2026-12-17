# LLP 0047.010.001, Read origin — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/observations103.txt, SHA-256 1d6660bf994bdc3a04f79f46d3c4806677907adcad36cbfafb428510a6208923

**Design Review & Counterexamples**
Superseding site-only ordering with destination-bound `write` and `stores` closes fixed-label swaps across distinct slices, and per-request FSMs avoid state explosion while keeping checks non-authoritative inside `Checked`. Three trace-level gaps remain:
1. *Index drift across writes:* `commit` and `input_address` both use unqualified `x8`. Mutating `x8` between them writes `after[i]` and `incoming[j]` (`i≠j`) while passing both `write` checks and `stores`.
2. *Unasserted hot reads:* In `solve`, `gather` and `combine` load `incoming` from unasserted `w11`/`w12` lanes; lane swaps or bad schedules there evade all seven assertions.
3. *Rigid store exclusion:* Forbidding any store outside `[row, latch]` blocks kernels needing prologue/epilogue initialization stores.

**Challenging Rust Comparisons & Beating Rust**
The 0.78× win over shipping Rust conflates layout and allocation (98.4 KB vs 120.6 KB) with codegen. Against fair baselines, K loses 1.04×–1.14× full-call and 1.32×–1.34× prepared (tuned/specialized Rust), on a noisy shared machine where the 37-branch late schedule remains rejected.

K can beat tuned/specialized Rust with the same guarantees by:
- *Hoisting `handler` guards:* Validate `edges` bounds and alignment once in `scan`; leverage the read-only slice / no-store trace proof to eliminate five per-edge branches from the hot `handler` loop.
- *Algorithmic parity:* Emit width-specialized (64/128-bit) and active-row schedules instead of fixed dense 256-bit full-table passes.
- *Unblocking late placement:* Use address-origin evidence to admit tighter schedules without weakening `Checked`.

**Disposition**
No ratification. Keep experimental and non-authoritative. Before broader adoption, require isolated benchmarks against tuned/specialized Rust, assertions covering `gather`/`combine`, and either cross-write index coherence or an explicit documented boundary.
