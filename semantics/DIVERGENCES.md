# Stage 0 divergences

[observed] This log records disagreement; it does not choose between the
specification, model, extractor and Pilot. No normative specification or Pilot
behavior was changed. The [stage plan](../llp/0002.001-semantics-stage-0.plan.md)
records the evidence boundary and corpus counts.

## D1: assignment bounds validation versus right-hand evaluation

[observed] Reproduce with:

```sh
./target/debug/laser verify semantics/corpus/evaluation_order.lsr
```

[observed] In test `assignment target before value`, `xs` has one element and
`zero` is zero; the statement is `xs[2] = 1 / zero`. Pilot reports
`E_DIVIDE_BY_ZERO`. The model reports `E_INDEX_OUT_OF_RANGE`. `laser verify`
prints this as the first differing verdict (index 1) and exits 1. The preceding
`unused inout validates the place` test agrees on `E_INDEX_OUT_OF_RANGE`.
The witness lives outside conformance goldens, so it does not silently turn
either interpretation into a passing conformance requirement.

[inferred] LLP 0001.018 §3.13 specifies left-to-right evaluation, and LLP
0001.002 §§5–6, 10 specifies checked indexing and uncatchable traps. It does
not explicitly distinguish evaluating an indexed assignment place from
validating its bounds. The model currently validates the target place before
evaluating the right-hand side. Pilot defers that bounds failure until after
the right-hand side. This needs a human specification decision, followed by
a regression fixture for the chosen rule. Neither evaluator is declared wrong
by this lane, and the model's interpretation remains Draft.

## Directed shift witnesses

[observed] `semantics/corpus/shift_boundaries.lsr` agrees on all three tests:
`1 as i64 << 63`, `128 as u8 << 1`, and `-1 as i53 >> 63` trap
`E_OVERFLOW`. The model computes left shifts as exact integer multiplication
followed by range checking, and checks counts against the named type's width.
These probes support that reading for the tested boundaries; they are not a
general arithmetic-refinement proof.

## Limits of this observation

[observed] Round 2's `corpus/frame_budget.lsr` returns `unknown` from the model
at 128 frames while Pilot reaches its own `E_STACK_OVERFLOW` limit.
`corpus/finite_frame_budget.lsr` is also model `unknown`, while Pilot passes
after 130 calls. Model frame limits are not specified language stack traps;
neither case can contribute an equal verdict. These are reported separately
from D1 as unknowns by the corpus script.

[observed] Tests and their reachable direct-call closures are compared.
Uncalled mains and run-only fixtures are refused. Effects, retention events,
identity-bearing state, stored/view-return backing and scheduling are outside
this first slice. Those refusals are not agreement evidence.

[observed] Pilot bounds assertion snapshots by depth and size. The model
exposes full values; missing or truncated evidence cannot establish equality.
Readonly view parameters use snapshots under call loans; stored or returned
views are refused. Execution fuel/frame bounds are not portable termination
contracts. The full remaining stage 0 work is in the plan.
