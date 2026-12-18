# LLP 0049.017, Composing checked operations — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/redesign148.txt, SHA-256 4e12492f64ef430e91870cc9ed717301d1ec755a27a527553328c9f35c7727aa

**Verdict.** 000, 002, 004 and 006 can go to experiment with conditions. 005 is correctly withdrawn. 001, 003 and the combined claim are blocked. Nothing was run.

## Blocking

1. **003 with 000: fuel.** Callees receive the unthreaded enclosing fuel, and 000 claims only option equality there. `plain(full)` needs more iterations than `plain(tail)`, so at boundary fuel `4*head+tail` is `some` while `3*head+full` is `none`. The partition law is false as statable. Add a fuel-adequacy lemma or a fuel-free spec. `none` also merges refusal, exhaustion and provider failure, so "including failure" is untestable.
2. **001: unused domain.** `selected` discharges `Implements` with `intro x y _`. With guard elimination deferred, no real K provider depends on `Accepts`, so the trial is model-only, which the research disqualifies.
3. **Combination.** Proofs attach to the u64 bitmap, the headline timing to u32 triples. The model apparently cannot express triples, and 006 will predictably refuse them at the first vector operation. Only the bitmap gets both, for a 5% effect.

## Conditions

- **000:** "traversal order plus lowered span" fails the unrelated-declaration test unless spans are root-relative. Otherwise charge the edits.
- **002:** add a helper that misreports its changed prefix, and record whether K or only the model rejects it.
- **004:** the arithmetic holds. It shows client results cannot detect a law violation, so test the law directly.

## Simpler alternative

Give the slots different domains in the handwritten lemma (head `length = w`, rest `Accepts`) and import the worker under two aliases beneath the existing `∀ run` `binding`. Swaps then fail without generation. A three-product head becomes the real provider that differs off-domain. Current `Implements` cannot admit that specialization, though LLVM already performs it for Rust. For speed, first try an interleave hint on the unchanged `plain` loop (untested).

## Comparisons

- **Matched Rust:** 1.000 from 341 triples up is probably the same LLVM loop. Diff the bytes before treating it as independent.
- **Where the gap is:** at 4,096, `coral_plain` (1.785) equals `coral_score` (1.782), so the gap sits in the worker under the required decomposition. A free schedule adds 1.14× there and nothing at 32,768, where every fast variant reads 1.49. No composition proposal can move the headline.
- **Headline:** 2.04× is the best of ten cells. Tuned assembly loses to tuned Rust at one triple (1.18 against 1.90) and to K at 17 (0.99).
- **Confounded control:** `sable_tuned` changes base, accumulator count and apparently authoring means (NEON) together. Add scalar-source eight-accumulator Rust and a four-accumulator run from the original base.
- **Noise:** link orders differ by 4–5% at small sizes, and `aligned` moves 3% in the column carrying the bitmap's 5%. Two orders cannot support that claim.
