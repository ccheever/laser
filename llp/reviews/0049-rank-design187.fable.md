# LLP 0049.017.010.003, A ranked rule at loop headers — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/design187.txt, SHA-256 e402dd237b89a463d6362c6b002705182d153270f2ad93d37d4ce837c854dd66

**Verdict: trial it; it is half the rule.**

**Gaps**
- It covers machine runs only. `Agrees` also needs portable `run` to emit the identical log; feed's is data-dependent. Without a relational invariant (header ↔ `while` head), authors write a recursive log spec plus two inductions: the per-algorithm cost in disguise.
- Add a distinct `Exit.header`; prove the rule once, generic in `e.read`; ordinary selection takes `cuts = []` only.
- `backwardTests` may miss feed's unconditional `b test`; rely on fuel exhaustion.
- Route: the encoder must then admit `nzcv` and backward branches, gated on this certificate.

**Tests**
Willow (one self edge, no loads, closed-form log) cannot falsify. Gate on feed: aliased `edges`/`trail`, full-capacity exit, a measure decreasing on one back edge only, reordered stores with equal final memory.

**Rival evidence**
- Rust entries share an author: one rival. They may elide writes K's `vacated` preserves. Did the 4,608 visits compare whole memory or the live prefix?
- Tuned Rust uses CSSC; add a baseline build.
- Arm64 is tested, not proven.
- Repeating sequences may flatter branchy loops; add non-repeating inputs.

**Speed, same ordered log**
- Cache the top in a register, removing the reload after `str`; the rule's replayed-memory invariant pays for it.
- Hoist the capacity check when remaining inputs fit; pair IDs.
- Vectorize `fare`: read-only, exact mod 2³².
- Eliding cancelling pairs needs a declared contract change.
