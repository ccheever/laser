# LLP 0049.017.011, incremental window proof, code review — Astra

**Family:** Astra
**Provider/runtime:** OpenAI gpt-6.3-astra via Codex CLI, high effort
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent code review of the same implementation and results before edge controls and rebinding. The independent K-only attempt and the performance measurements were incomplete.
**Input:** Laser-Ibex3.M7rKdG/panel/increment216.txt, SHA-256 7c5269f06cfe2cebe164ca4f087e25b59115859bda8df20da514b5288902a7c6

**Independent review — Draft experiment**

**Blocker — shared-proof evidence.** The incremental log includes `clamp32`, `bump`, `rebuilt` and `closed`. The supplied `old/proof.log` and `next/proof.log` omit all four. They do not establish that both recomputation layouts passed the revised proof unchanged. Rebuild all three variants from identical hashed proof sources, retain generated modules and axiom reports, and bind each to its measured images.

**Proof validity and modularity.** The update equation correctly accounts for pushes, cancellations and removals, including saturation and pre-clamp overflow. The two-phase rank strictly decreases even on zero-consumption fallback. `Loop.run` genuinely replaces bespoke induction while preserving replay and ordered prefix composition. Restricting initialization to cursor zero matches the existing entry contract. Reuse remains dependent on instruction-shaped simplification, fixed fuel and `carry_end` tactic alternatives. This establishes a promising shared invariant, with generality still untested.

**Controls.** Eligibility remains conditional. Recovery distinguishes identical histories with different routing, but reaching `pair` differs from executing the paired load when the first input pops. Add direct load witnesses and independent mutations for paired pop, cancellation, excessive increments and missing saturation. Restore a successor-sensitive mutation alongside the weakened `Motion.done`. Update the stale `Reschedule` commentary.

**Rust fairness and speed.** Renew matches policy, while optimized Rust can eliminate intermediate writes and inline publication. Volatile retained Rust imposes additional constraints. Neither isolates ordered-history cost. Include both Renew policies in the same crossover, inspect emitted stores, and report isolated and integrated paired intervals, code size and stack costs. Trail has no shipping Rust baseline.

Try caching the second pushed value as top, preserving it across cancellation and invalidating it after removal. Also bypass redundant pair retesting after scalar append, with a proved scalar self-edge. Preserve every write and publication.

Performance and fresh-author transfer remain open. No ratification.
