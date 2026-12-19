# LLP 0049.017.011, Composition by contract, code review — Astra

**Family:** Astra
**Provider/runtime:** OpenAI gpt-6.3-astra via Codex CLI, high effort
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent code review of the same implementation and results before revisions.
**Input:** Laser-Ibex3.M7rKdG/panel/outer199.txt, SHA-256 79f9481033cadd669b531b7b75f9e20d4c76ce40f6673ec1c0b033c97dcbadc2

**One binding blocker and two narrower model gaps.**

1. **`Outer.Runs.call` loses the linked provider binding.** Its `entries` and `bottom` are existential constructor parameters. The history retains only `c` and the edit log. Consequently, `complete` identifies the nested caller but does not require its execution against `p.binding.entries`. `CallOp.check` fixes branch symbols and destinations, leaving room for different leaf words at those destinations. `matchesProvider` constrains the selected provider independently. `returnPath` supplies the intended `Recorded` witness, but the exported conclusions discard that connection. Index `Runs` by the permitted bindings or retain the entries and stack bottom in its history. Require the exact selected binding and `r.base` in `complete`.

2. **Outer text can overlap readable input.** `Placed.separate` excludes both nested images from `r.area`. The additional outer-text exclusions cover stack, destination and editable storage. They omit readable input. For example, `src = body.origin`, `len = 1` and `m body.origin = some 0` permit a modeled input different from the linked first instruction word. For a unified-memory interpretation, require `∀ q, r.area q → apart q 4 origin 64`, or establish consistency for permitted read-only aliases. This distinction matters when interpreting the modeled execution as a physical execution.

3. **`Outer.one` admits an unpublished narrow store.** The fallback to `ArmBlock.next` accepts `.act (.store …)`, which sets `result` without updating `Cpu.mem`. A subsequent RET can therefore produce a `Runs` witness missing the physical store. Reject this operation in the outer interpreter or implement its publication explicitly. The supplied decoded `settle` uses the dedicated wide-store case and avoids this defect.

I found no concrete x6 branch-displacement, frame-offset, packing or dirty-upper-half error. The pending non-vacuity witnesses should instantiate both selectors and rejection against the actual linked placements.

**Rust comparison.** The 4,608 visits establish differential correctness evidence. Neither indirect Rust calls nor the C driver's optimization setting establishes an optimized or shipping Rust baseline. Compare equivalent inlined Rust and actual shipping Rust separately, with paired timings and memory costs. K could hoist the fare mask, accumulate low bytes using bounded SIMD reductions, and add the live count once. Preserve ordered edits, initialized-prefix bounds, rejection and ABI behavior.

The inspection remains non-selecting. Exporter fidelity, instruction-model fidelity and default generated K behavior remain outside these conclusions.
