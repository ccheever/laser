# Stage 0 divergences

[observed] This log preserves disagreements and their dispositions. The
[stage plan](../llp/0002.001-semantics-stage-0.plan.md) records the evidence
boundary and corpus counts. D1's original observation below predates its decision.

## D1: assignment bounds validation versus right-hand evaluation

### Original observation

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

### Decided — 2026-10-23

[observed] Decided 2026-10-23 by the retrospective 2 panel, two to one:
[Astra](../llp/reviews/0008-retro-02.astra.md) and
[Grok](../llp/reviews/0008-retro-02.grok.md) favored checked place formation;
[Fable](../llp/reviews/0008-retro-02.fable.md) dissented. The
[disposition](../llp/0008-improvement-loop.rfc.md#retrospective-2--2026-10-23-the-matched-native-comparison-read-by-the-panel)
and [P59](../llp/0007-v0-implementation.plan.md#checked-assignment-places--2026-10-23)
record the adopted contract and dissent.

[confirmed] ccheever's lane instruction, 2026-10-23: evaluate the base and
each index once, in written order; validate the indexed/projected place and
establish its applicable reservation; then evaluate the RHS; then store.
Plain and compound assignments, nested record/list projections, and object
handles follow this rule. Each `inout` place is validated at its position in
argument evaluation, before later arguments. Thus `xs[2] = 1 / zero` traps
`E_INDEX_OUT_OF_RANGE` when `xs` has length one. Compound assignment reads
the old value before evaluating its RHS. Existing reservation checks and
cleanup remain in place.

[observed] Regression fixtures (with expected records) are under
`tests/conformance/evaluation/`: `assignment_effects.lsr` (index/value order
and one index evaluation, plain and compound), `assignment_bounds.lsr`,
`inout_before_value.lsr`, `value_before_inout.lsr`, `compound_bounds.lsr`,
and `nested_assignment_bounds.lsr`. `tests/native/assignment_order.lsr`
covers these in both emitters plus object-handle assignments, the final
nested index, and successful nested stores. The original corpus witness
is retained unchanged.

[observed] `scripts/verify-corpus.sh`, 2026-10-23, at
`7f0848a44c46fa0b933fd53515278c97ad9d9430` (clean before, dirty after):
before: 21 embedded, 145 refused, 18 equal (60 tests), 1 divergent,
2 unknown, 0 errors; after: 26 embedded, 146 refused, 24 equal (68 tests),
0 divergent, 2 unknown, 0 errors. `evaluation_order.lsr` now agrees on
both tests. Five new fixtures embed; `nested_assignment_bounds.lsr` is
refused because `Row` is outside stage 0. The model hash is unchanged
(`83a56d13afd0b59aa20c54c7ea0ec2c7195d9859c6f6b960bfbf8dc6ec31e84b`).
The script still exits 1 for the existing two model-budget unknowns below;
no new divergence was observed.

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


## Slice 3 value layer and refusals — 2026-10-23

[observed] The ten test verdicts in `corpus/value_records.lsr`,
`corpus/lexer_text_lists.lsr` and `corpus/recursive_records.lsr` agree with
Pilot. This includes a failed assertion whose two operands are records,
source-order construction with declaration-order comparison, nested field
mutation, disjoint field reservations, recursive payloads and Result
propagation, UTF-8 scalar splitting, and integer conversion bounds. No new
unresolved divergence was found in those cases. D1 is still undecided; its
assignment evaluator and witness were not changed.

[observed] The lexer package's 28 tests and the parser package's 46 tests are
all refused at extraction, rather than reported equal. Every closure reaches
floating point and decimal Number operations. JSON printing, templates and
trace effects are additional blockers; the parser also reaches Parser object
handles in 42 closures. One test per package reaches fake capabilities and
host I/O. `lean-refusals` reports per-construct affected-closure counts; reasons
overlap and unsupported parent types can mask more detailed operations.
These are coverage limits, not observed behavioral divergences or decisions
about which semantics to adopt. The dated stage-plan section has all counts.

[observed] `corpus/loop_refusals.lsr` passes all five Pilot tests and is refused
for its float, object, contract, template/effect and non-string Display uses.
The global stored-view/result and frame-budget fences remain. String repeat
output above the model's one-million-byte allocation budget is unknown,
separate from language traps; empty output avoids allocating by repeat count.

## D2: fractional float-to-integer conversion — decided 2026-10-23, pending ratification

[observed] `laser test semantics/corpus/numeric_surface.lsr` reports failed for
`fractional integer conversion`: `i53.try_from(7.5)` is Some(7), so `is_none()`
is false. The Draft model returns None, so the same assertion passes. Reproduce
the differential verdict with `laser verify semantics/corpus/numeric_surface.lsr`.
The witness is outside conformance goldens. This describes the slice 4 baseline.

[observed] D2 was **decided 2026-10-23 by the orchestrator under LLP 0008's operating rule, pending ratification; Pilot changed on lane-d2**
(LLP 0007 P62). The model retains its exact-integer interpretation. This
worktree does not contain the other lane's Pilot change; its local differential
run still records the pre-integration difference honestly.

[inferred] LLP 0001.002 §6 requires explicit float/integer conversion and names
nonfinite and out-of-range failures, but does not specify the fractional-input
policy of `try_from`. The orchestrator selected the model’s exact-integer interpretation under
LLP 0008; that operating decision remains pending human ratification.

[observed] D1 remains decided and implemented under LLP 0007 P59. References
above saying it is undecided describe historical slice 3 evidence, before P59.


## Slice 4 round 2 reviewer witnesses — 2026-10-23

[observed] `numeric_round2.lsr` pins Pilot's shortest strings at 2^89 and
2^-24, invalid exponent signs in both Number APIs, leading-zero Number lexemes,
and accepted leading-zero float literals. Pilot passes five tests and traps
E_TYPE_MISMATCH on the two invalid `to_f64` tests. Invalid `to_i53` returns Err,
so the review's proposed identical outcomes for both APIs would disagree with
Pilot. The strict grammar is shared; the public error outcome is API-specific.

[observed] `free_close_failure.lsr` fails its assertion in Pilot;
`free_close_return.lsr` passes. They pin ordinary free-function dispatch rather
than designated-method cleanup. CLI regressions pin ordinary `old(1)` and
`old()` as checker E_TYPE_MISMATCH / Pilot incomplete on this branch, contrary
to the review's claimed pass. The extractor now uses checked snapshot identities
and refuses malformed checked operands without indexing absent arguments.

[observed] `resource_identity.lsr`, `resource_closed_evidence.lsr`,
`resource_double_close.lsr` and `resource_cleanup_order.lsr` are checker refusals
and Pilot incomplete, not executed passing programs: respectively missing Eq;
missing Eq plus moved/discarded handles; use after move; and unclosed plain
binding. Direct Lean regressions independently cover id comparison, recursive
closed-state JSON, cached typed close success and frame accounting, and reverse
cleanup. A CLI regression verifies the extractor obeys supplied checked cleanup
order. These model-only checks do not establish Pilot agreement for programs the
checker rejects; Pilot's closed fast path still returns unit in `close_value`.

[observed] `resource_assertion_cleanup.lsr` fails with an open-only resource
trace in both evaluators. LLP 0001.002 §10 says assertions trap and forbids
arbitrary Laser cleanup after a trap. The review's claim that assertion failure
should unwind using was not adopted; neither evaluator changed that policy.
CLI regressions pin malformed tuple/record evidence and missing List arguments
as comparison unknown, and mixed outside/core packages as refused with both
inventory counts intact. These are evidence/extraction defects, not language
policy changes. D2 remains the only local numeric divergence pending lane-d2.
