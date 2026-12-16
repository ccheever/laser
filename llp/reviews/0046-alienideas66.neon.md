# LLP 0046, Direct control in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/alienideas66.txt, SHA-256 6292068abf8596a092083aceb1cc702002e6edb4894274318335393d0ad40642

**One Sub-RFC: Certified Relational Evidence and Caller-Enclosing Regions**

The query/interpreter already handles W/X definitions, flags, edges, branch counts, `nonempty_first_element`, and dynamic replay. The genuinely new Alien takeaways are discharging `open` obligations statically, gating selection on certificates, and measuring boundary cost before cloning.

### Ranked Directions
1. **Relational range & versioned-loan facts:** Extend the region analyzer to mathematical-integer bounds (`0 ≤ offset ≤ len − width`, wrap checks, cursor steps) and separate slice extent from mutable-content versions. Bind immutable-descriptor facts (e.g., validated `graph` indices) to loan identity and incoming edges. *Falsifiable outcome:* discharges all `open` obligations in `join`, `initial`, and an undisclosed holdout routine; rejects wrong-column, stale-view, and straddling-write negatives.
2. **Caller-enclosing fusion & boundary cost report:** Let a programmable region enclose its caller loop and report per-edge boundary costs (moves, spills, live-register pressure, weighted surviving guards). *Falsifiable outcome:* removes the 1,095-call boundary on Ibex3 without new spills, closing the 9–14% `live_tuned_kexact` gap.
3. **Certified grant gate:** Require a lowering gate tying each selected region to a checked precondition certificate and exact body identity; stale certificates error, uncertified calls take portable K. Keep ABI choice independent of guard removal. *Falsifiable outcome:* mutating any caller guard or region word deterministically blocks selection.
4. **Explicit private proved entry (deferred):** Only if fusion spills or bloats code, allow one direct-edge worker. *Falsifiable outcome:* beats both fused and checked baselines end-to-end.

### Strongest First Experiment & Simpler Path
Skip automatic cloning and precomputed plans (96/113 graphs get ≤1 reuse). Run LLP 0046.045’s 2×2 (inner call vs. caller-enclosing fusion × retained vs. loan-certified `b.hs`), gated by Direction 3, plus an **undisclosed holdout** with the compiler frozen. Expect fusion to dominate: `b.hs` executes on only 1,040/15,327 rows (6.8%), too small to explain a 13–20% gap.

### Challenging Rust & How K Can Beat It Safely
Shipping Rust conflates layout with codegen; tuned safe Rust (`live_tuned_kexact`) currently beats K because LLVM fuses the outer loop. Yet safe Rust hits two walls without `unsafe`: data-dependent bounds checks on loaded indices (`graph`) and heuristic register allocation across 8 GPRs + 4 vectors. K can beat *optimized safe Rust* with identical guarantees by combining **loan-bound immutable-data certificates** (discharging checks LLVM must keep) with **explicit fused register placement** (eliminating call boundaries and spills), measured against both shipping and target/layout-matched safe Rust.
