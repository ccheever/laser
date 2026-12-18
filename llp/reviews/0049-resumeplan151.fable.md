# LLP 0049.017.008, Resuming an edit — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/resumeplan151.txt, SHA-256 e746be02b88c155834c5c6be0bc8b38ee1f87ed19dfb7488614afbd3ff10ba92

**Verdict: largely yes, with two blockers.** I reviewed the packet text only; nothing was compiled or run.

**Traversal proof: sound on reading.**
- `append` correctly needs no disjointness.
- `frame` covers the stopping word and excess capacity.
- `Describes` under `Separate` pins the answer uniquely, since a later stop contradicts `stopped`.
- It covers only a pure, position-independent `f`, so it supports no decoder-scratch reuse claim.
- `split` returns committed words while `walk` returns pending, so state the bridge lemma.

**Blockers**
1. **Vacuous success.** Every failure still collapses to `none`, and the nested rule adds more ways to fail. The caller lemma must be an equality, `split.apply … = some …`, for every valid input. An implication from `some` breaches your own withdrawal criterion. Either drop the Trial's "trap, model failure and running out of steps are different" or add an outcome type.
2. **Hook contract unstated.** Quantifying over arbitrary `p` and `c` needs an explicit hypothesis in `walk` terms: totality on valid views, guard-stop with unchanged heap, and `status ≤ len`. The Revision does not say whether the W store landed; without it, the instantiation with the connected service is hypothetical.

**Evidence gaps**
- **Loop bound:** no client contains a loop, so the per-loop bound clause is unexercised.
- **Stale heap:** one between `split`'s two calls is invisible to `last` when `n > cut`. Only whole-heap equality catches it, and only if initial `dst` differs from `f(src)`. Give each mutant a witness input and a proved inequality, not a failed proof.
- **Zero as data:** unreachable with the zero-stopping identity; only the changed operation can show it.
- **Wording:** "rejects before writing" and "may write only to the destination" exceed final contents. Reword both as heap-unchanged.
