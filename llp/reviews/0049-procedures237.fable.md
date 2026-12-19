# LLP 0049.017.013, Checking callers — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/procedures237.txt, SHA-256 1e8b5413794c36c5ca20422efeab58ff48722eee174b33abd603a3f512b503f2

Not a ratification.

**Blockers**

1. The second extent is unspecified. The packet checker admits one view (`viewFor`, `explore`, `Cut`), and `.bound` accepts only immediate compares, so `cmp w3,w1; b.lo` has no rule. State the header invariant: `index + remaining = left.len₀ ≤ right.len₀`, unsigned.
2. `lift` never reads after a write, so stale-sample rejection has nothing to bite on. Add a reread before the freeze.
3. Non-link entry is unowned. `b` or `cbz` to a helper start (stale x30) and SP imbalance at `ret` appear in neither obligations nor discriminators.

**Advice and tests**

- `combine` is commutative, so swapped arguments at its two continuations are undetectable. Call `difference` twice.
- Place decoys inside and outside the selected interval. Only the outside one tests soundness.
- A missing frame passes dynamically at length zero, so require static rejection.

**Rust comparison**

Three `bl` per element against inlined, vectorized Rust is predetermined and measures call cost. Rust should use `zip` with matching target features and confirmed vectorization. Add a K-inlined schedule from the same contract as the isolating control. Out-of-line Rust pays AAPCS clobbers, so a K win there proves little.

To beat Rust, prove one commutation lemma from purity, disjoint edits and no observers, relaxing global order. Then admit a frameless NEON schedule with overlapping load-before-store blocks and a masked carry for short rows, where K took 43.7–50.2% longer.
