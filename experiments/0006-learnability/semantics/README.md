# Bounded execution-semantics pilot (preregistered before model calls)

Date: 2026-10-20. Version: surrogate-v1. These cases are handwritten, not sampled,
so they have no generation seed. The parent PLAN.md fixes cohort shuffling with
seed **20261020**. The suite's recorded metadata value 6036038040 does not drive
case generation or parent shuffling.
`cases()` freezes eight task templates × four arms = 32 prompts.
No code runs on import. Python standard library only; no services or installs.

[observed] Laser has no executable compiler. This deliberately small executable
surrogate is **not Laser**, its proposed semantics, a compiler milestone, or a
production language. It studies methods suggested by
[LLP 0006.036](../../../llp/0006.036-learnable-execution-semantics.rfc.md#experiments-that-isolate-the-claim),
[LLP 0006.038](../../../llp/0006.038-generation-ordered-syntax.rfc.md#experimental-decomposition),
and [LLP 0006.040](../../../llp/0006.040-language-model-codesign.rfc.md#establish-a-small-executable-reference).

## Frozen hypotheses and comparisons

[inferred] H1: worked transitions on different programs improve first-attempt
complete semantic correctness over the reference plus I/O baseline. The trace
arm adds context and information; its full character/word and actual model token
cost must be reported. This is not a token-matched causal estimate of trace form.

[inferred] H2: unfamiliar spelling and tree encoding reduce accuracy or increase
time relative to the same AST in a familiar Python-shaped subset. APIs, program
trees, reference rules, teaching examples, inputs, and grading are shared. This
tests representation novelty as a bundle, not a pure source-order effect or the
merit of an encoding after matched training.

[inferred] H3: moving the identical constraint/reference block from the start to
the end changes completion accuracy/time. Baseline is context-first; order arm is
context-last. This is a prompt-order test; source/evaluation order never changes.

The four arm names are `baseline`, `traces`, `unfamiliar`, and `context_last`.
Six tasks predict exact output/state. Two select a single complete candidate
body/repair from four choices. Selecting finite candidates is a constrained
construction proxy, not open-ended software generation. All return strict JSON.
The grader never evaluates submitted source. Only one choice is accepted.

## Fixed task families

1. Sequential revision reducer with stale and future events.
2. Streaming decoder with invalid bytes and flush boundaries.
3. List alias mutation versus explicit copied snapshot iteration.
4. Aliased handle lifecycle with denied use and duplicate close.
5. Nested branch/loop state with carry across rows.
6. Queued callback revision checks and state changes.
7. Select a body preserving a resource obligation in both branches.
8. Select a repair making subscription cancellation effective.

Two teaching programs are separate from these eight held-out compositions:
filter-and-accumulate and a simple acquire/use/close sequence. Every arm receives
the same reference and their input/output examples; only `traces` additionally
receives their worked states. Teaching programs contain no held-out answers.
This is a fixed small pilot rather than a representative dataset or a measured
train/test split; all tasks and oracles were authored in one session.

## Oracle and safety boundary

`suite.py` implements a bounded AST evaluator; familiar text is parsed with
`ast.parse` and a whitelist, never `eval`/`exec`. The unfamiliar encoding is a
bijective tagged-tree JSON serialization. Unsupported syntax fails. Prediction
labels are handwritten separately from the evaluator. Choice labels are checked
against every complete candidate on both boolean inputs, with independently
specified lifecycle requirements. `validate()` checks round trips, labels,
negative answers, invalid JSON, duplicate keys, extra fields, and semantic
mutants (reversed loops, inverted equality, copied bindings, ignored cleanup).
The report records failed obligations rather than stopping on the first one.

Run `python3 experiments/0006-learnability/semantics/suite.py validate` to write
`validation.json`; `... suite.py cases` emits prompts. `... suite.py freeze`
writes `cases.json` and SHA-256 inventory `freeze.json`. Parent should freeze
before model calls and preserve raw responses and actual call metadata.

## Interpretation limits fixed before calls

No training, weights change, model simulator, parser throughput claim, or Laser
runtime claim. No evidence about real agent loops with tools, open construction,
larger programs, overflow, async schedules, product ports, or deployment cost.
Python-shaped familiarity and novel token costs are intentionally not controlled
away. Eight paired tasks per arm have wide uncertainty and likely ceiling risk.
Multiple arms from one family in a shared model context can leak answers; parent
must use isolated tool-free calls and randomize task/arm order. Different seeds
are repetitions of identical tasks, not independent new tasks. Report model and
family, reasoning budget, response tokens, wall time, refusals/errors, strict
format failures, and task-paired results; do not select a winner using token
count alone. Ground truth shares an author with the interpreter: handwritten
labels and mutation tests reduce but cannot remove correlated oracle error.

## Provenance

[observed] This README, implementation, frozen cases, and local validation are
experiment artifacts. No actual model results are embedded here. Source and
artifact hashes are emitted by `freeze`; RFCs remain Draft. Hypotheses and
limitations are [inferred], not ratified design decisions.

Before calls, the first validation exposed two wrong handwritten labels. Manual
walkthrough, independent of the evaluator, corrected them: nested rows leave
(carry,subtotal)=(2,3), (4,8), (5,0), hence [5,[3,8,0]]. Callback values 5 and 13
advance generation to 3; cancellation advances to 4; the queued generation-4
callback adds 7 and advances to 5, hence [5,20,[5,13,20]]. The labels were corrected
for these explicit semantic reasons; no model responses informed the corrections.
