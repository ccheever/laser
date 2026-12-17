# LLP 0046, Direct control in Laser K — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/consumer91.txt, SHA-256 968a1332134921b9045c1803f045446354d54ed0722aa13559a40dd20b1a998f

Independent challenge from the packet alone; nothing run, nothing ratified.

**Comparisons**
- **Shipping:** the 21.8–22.7% win is over a rebuild and comes from representation, not K. Report liveness's share of whole emission and the shipping binary alongside.
- **Specialized:** three confounded advantages (precomputed facts, scratch clearing, skipped passes). Port each to K singly, or 11.5–13.1% stays uninterpretable.
- **Matched:** safe Rust pays bounds checks on `incoming[a>>2]` yet wins by 3.0–3.7%, so K's deficit is probably outside the rows. Suspects: per-invocation loan and size rechecks, the un-inlined C boundary, the zero-scan prepass in `solve`, and `force_all_checks: true` if it reaches the solver body. Regress time on rows×passes versus calls. Give the handler-free policy its own matched pair.

**Where K can win**

Rust can copy any layout. K wins durably only where the guarantee costs safe Rust something:
- Facts surviving calls: zeroed, exact length, `reg<64`, no handlers and forward-only graph as validator or writer postconditions. These remove the prepass, the per-edge branch, the edge-offset loads and the confirming pass on acyclic functions.
- Proved data-dependent indices at consumer lookups, not only in the solver.

**Generalize**

Not "multiple methods": one validation yielding evidence that many consumers hold, each declaring its footprint (fields read, ignored, widened) and result facts. Two methods become two footprints.

**Alternatives**
1. One width-parametric method with two listings; more readable than two named methods.
2. Move `choose`, speculation and restart into K; today selection and ownership sit in Rust.
3. A K lookup returning a RegSet in registers, testing conventions at the real consumer.
4. `solve` sets `incoming = after | uses`: retain one column, derive live-in at read.
5. One module-level column with validated per-function offsets, replacing per-function Vecs.

**Falsifiers**
- A third, non-liveness consumer needs new checker rules or the Python driver: not general.
- With boundary and rechecks removed, K still loses per row to bounds-checked Rust: evidence buys no speed here; argue memory and auditability only.
- Retained capacities don't fall, or widening at reads erases the emission gain: drop the compact consumer.
- Region-to-region calls need per-pair glue: not composable.
- Selection counts can't be read from the delivered artifact: required selection is unproven.
