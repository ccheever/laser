# LLP 0046, Direct control in Laser K — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/solvergate68.txt, SHA-256 e7bb2f797d90cf4054344a2ca52fd299a7d065568c558cd3b6d6ea5cd8caceca

## Holdout: bounded chain walk

Read-only `next: [u32]`, `start: u32`, `limit: u32`; returns u64. n = len(next), NONE = 2³²−1, V = [0,n) ∪ {NONE}.

- If start ∉ V or any next[i] ∉ V, return 2⁶⁴−1.
- Else c₀ = start, cₖ₊₁ = next[cₖ] while cₖ ≠ NONE; K is the least k with cₖ = NONE, infinite on a cycle. Return K if K ≤ limit, else limit+1.

Boundaries: n=0 with start=NONE → 0; valid start with limit=0 → 1; K=limit → K; self-loop → limit+1; cycle at limit=2³²−1 → 2³²; dirty upper bits in W inputs.

Negatives: start=n; n=0 with start=0; next[i]=n; one bad unreachable entry.

Each address comes from the previous load; bounds rest only on validated immutable contents, the solver's open class without SIMD, edits or rows.

## Critique

- 475/475 and 46/46 show replay agreement only. With 17 spans open, the graph carries fewer guarantees than safe Rust. The equal-guarantee candidate is this graph plus runtime checks at those sites; time it.
- Comparator and graph share an author, so errors are common-mode. Attribute the three Darwin instructions to adapter or body before timing; the RFC demands exact agreement.
- Rejecting limit 2⁶⁴−1 and nonzero scratch is public behavior; confirm the portable body and every Rust control match.
- Digest unchecked; RFC text truncated after "code size,".

## Rust controls

The new traversal mirrors K's schedule; add a blind-authored one. Add unchecked Rust behind identical validation as the ceiling. Publish residual panic sites, flags and vector width per control, plus graph-size and handler-density distributions. Small prefixes time the call and validation, not rows.

## Beating Rust

A checked validation witness would remove the data-dependent successor and edge checks safe Rust must keep, alongside fixed v0–v3 residency and no unwind paths.

## Advice

Keep the six operations pending independent encoding agreement. Revise gate and controls as above. Withdraw any reading of the replay as bounds or performance evidence. No ratification.
