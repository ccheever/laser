# Language learnability pilot results

Run: 2026-10-20–21, America/Los_Angeles. All six proposals remain Draft.

[observed] The first round completed **124 matched task/arm trials across two
model families**, using 126 model CLI invocations. It also ran 21 actual Rust
compile/runtime boundary checks and 24 deterministic construction sequences.
The model trials show a ceiling on these small tasks once output formatting is
separated from answer content. They do **not** select a language syntax,
establish a training benefit, or demonstrate faster continuous programming.

[inferred] The clearest useful result is the distinction between semantic
constraints and presentation. Nominal types enforce specified domain
distinctions; labels and compact context alone do not supply that guarantee.
The checked editor protocol works on the bounded examples, but these models
mostly submitted a complete expression at once. A live construction advantage
needs a harder interaction experiment.

## Protocol and evidence

[observed] The [plan](PLAN.md), [task/source manifest](raw/cohort-1/manifest.json),
and all 62 [first prompts](raw/cohort-1/cases.json) were frozen before task calls.
The subjects reported `claude-fable-5-1` and `grok-4.7`, both requested at low
reasoning effort. Those effort settings are not assumed equivalent. Each trial
used a fresh conversation, tools disabled, a fixed 180-second deadline, and
the same behavioral obligations within its matched task. Construction allowed
up to three turns in either arm; private grading was never repair feedback.

[observed] All 124 trials reached a terminal record. No timeout, provider error,
or reported tool use occurred. Primary strict acceptance was 40/62 for Claude
and 62/62 for Grok. These totals combine different task kinds and are an audit
of the cohort, not a useful model ranking. The calls reported 52,337 output
tokens in aggregate; per-arm fresh/cache/output accounting is in the
[summary](raw/cohort-1/summary.json). CLI/system overhead differs by provider.

[observed] The [full results](raw/cohort-1/results.json) link by provider and case
ID to raw prompts, responses, CLI events, receipts, elapsed times, and grades
under `raw/cohort-1/trials/`. The
[original source snapshot](raw/cohort-1/frozen-source/PLAN.md) preserves the
exact instrument revision. Initial readiness probes are separate from trials.
The first Grok probe exposed that this CLI treats an empty allow-list as its
default tools; an explicit deny-list produced an empty declared tool set before
any task call. Every task receipt was audited for tools and model IDs.
The [offline evidence audit](raw/cohort-1/evidence-audit.json) replayed all
126 responses through the frozen parsers, public feedback and graders: all
942 consistency checks passed, with the same 124 outcomes.

## 1. Learnable execution semantics — LLP 0006.036

[observed] Eight matched tasks consisted of six exact output/state predictions
and two finite candidate selections. Every arm had a semantic reference and
two unrelated input/output teaching examples. The trace arm added worked
transitions for those teaching examples. It did not supply task solutions.

| Arm | Claude strict | Grok strict | Claude median seconds | Grok median seconds |
|---|---:|---:|---:|---:|
| Familiar baseline | 4/8 | 8/8 | 3.13 | 7.49 |
| Additional worked traces | 4/8 | 8/8 | 4.41 | 7.85 |
| Same constraints placed last | 4/8 | 8/8 | 3.73 | 7.26 |
| Unfamiliar tagged-tree encoding | 3/8 | 8/8 | 3.63 | 9.18 |

[observed] Twenty-one of the 22 failed one-shot trials contained a correct
terminal JSON object with preceding prose. A **post-hoc** deterministic
[format sensitivity analysis](raw/cohort-1/format-sensitivity.json), chosen
after noticing early format failures, extracted only a single terminal JSON
object without editing any values or choosing among alternatives. The primary
scores remain unchanged. Under this analysis, Claude's semantics counts become
7/8 baseline and 8/8 in each other arm. Grok's counts stay 8/8 throughout.
The remaining baseline error was a wrong final accumulator despite a correct
history. This is one task observation, not a reproducible teaching effect.

[inferred] These tasks are too easy to compare semantic learning once the
response protocol is handled. The next useful test should use unseen, harder
compositions and repeated paired trials, with output structure controlled
equally across arms. Weight updates, sample efficiency, and transfer to real
implementation remain unmeasured. The 307 grader controls and 13 rejected
semantic mutations validate the instrument; they are not model successes.

## 2. Local reasoning boundaries — LLP 0006.037

[observed] Six generation/requirements-edit tasks compared ordinary complete
context, curated local context, and explicit role/footprint statements.
All arms contained every relevant behavioral fact. The ordinary packet added
only three explicitly irrelevant facts; the explicit packet repeated existing
rules as a boundary declaration. This is a small presentation screen, not a
test of compiler-derived retrieval or large repository context.

| Arm | Claude strict | Grok strict | Claude median seconds | Grok median seconds |
|---|---:|---:|---:|---:|
| Ordinary context | 4/6 | 6/6 | 5.25 | 6.70 |
| Curated context | 5/6 | 6/6 | 5.48 | 7.18 |
| Explicit roles/boundary | 4/6 | 6/6 | 3.85 | 6.53 |

[observed] All five Claude failures here were prose around otherwise correct
JSON programs. The post-hoc extraction yields 6/6 in every arm for both models.
No private fixture failure remains in this particular suite after extraction.

[inferred] Neither local retrieval nor semantic interface locality is validated
by this ceiling. The follow-up needs substantial irrelevant context, missing
facts requiring expansion, stale packets, and actual distinct interfaces;
manual packet-preparation time must be counted. Do not interpret these timing
differences as a scalable retrieval result.

## 3. Generation-ordered syntax — LLP 0006.038

[observed] Moving the identical constraint block from first to last changed no
primary correctness outcomes in either model. The construction below also gave
both arms the same types and requirements before generation. Neither experiment
changed source evaluation order or exercised fill-in-the-middle inference.

[inferred] This supports keeping prompt order, typed context, and stored grammar
as separate experimental variables. There is no evidence here for changing
Laser's syntax. Source-order and infilling comparisons still need an equivalent
round-tripping representation and realistic open-ended generation tasks.

## 4. Checked construction and Jev — LLP 0006.029

[observed] Both whole-expression and checked-batch arms passed all six tasks in
both models. Claude needed a second call on the callback task in each arm after
emitting two candidate objects plus correction prose; Grok needed no repair.
Thus there were 7 calls per Claude arm and 6 per Grok arm. No behavioral oracle
was exposed in either repair; the feedback only rejected malformed JSON.

| Subject | Whole-expression median | Checked-batch median | Median paired batch-minus-whole |
|---|---:|---:|---:|
| Claude | 3.41 s | 3.72 s | +0.51 s |
| Grok | 4.93 s | 6.17 s | +1.26 s |

[observed] Eleven of twelve accepted batch submissions replaced the whole tree;
one replaced a subtree in the working-expression edit. Every accepted edit was
already complete. No model-produced incomplete progression or mid-build user
steering occurred. First accepted edit therefore nearly coincided with task
completion. These data measure interface feasibility and round-trip cost,
not a real-time construction benefit or a specialist/planner comparison.

[observed] Separately, 24 deterministic edit sequences passed, including atomic
rollback, stale revisions, branch/resource obligations, incomplete closures,
and stale test evidence. Four deliberately broken policies were detected.
The tiny checker’s 720 warm samples had p50/p95/p99 of approximately
0.0024/0.0090/0.0102 ms; editor processing plus JSON feedback had
0.0705/0.1363/0.1623 ms. See [raw timing and controls](construction/raw/validation.json).
The recorded first-check field was mislabeled: setup had already called the
checker. A [label correction](construction/raw/timing-label-correction.json)
preserves the original measurements and identifies it as warm.

[inferred] A fast checker can coexist with seconds of model latency. The useful
follow-up is harder multi-step changes with a scheduled requirement correction,
measuring accepted behavior and completion while allowing either arm to choose
batch size. The current experiment does not justify a per-token model call or
prove that Jev can program continuously at human-interaction speed.

## 5. Error-detecting redundancy — LLP 0006.039

[observed] The [Rust matrix](boundaries/rust-results.json) produced all 21
expected outcomes using the installed Rust 1.94.0 compiler:

| Outcome | Cases | Meaning |
|---|---:|---|
| Valid accepted | 9 | Includes unusual valid directions, zero and maximum input |
| Static rejection | 3 | Unknown field, cross-domain nominal ID, nominal unit mismatch |
| Checked conversion rejection | 2 | Fractional seconds and wire-range overflow |
| Compiles; independent behavioral oracle detects error | 7 | Swaps, alias interchange, wrong same-domain value, rewrap, scale, stale token |

[observed] Record labels accept same-typed arguments in the wrong roles.
Nominal ID types reject a cross-domain exchange but accept the wrong value of
the right domain. A nominal generation token alone does not establish freshness.
The Rust conversion's exact-seconds contract differs intentionally from the
model task's ceiling-seconds contract; their outcomes are not pooled.

[inferred] Targeted domain distinctions have a demonstrated rejection boundary.
There is no evidence here that they improve agent authoring speed: the model
arms changed presentation, not the type system. Real authoring/repair with
nominal types, conversion maintenance, and runtime/ABI cost remains to test.

## 6. Language/model co-design — LLP 0006.040

[observed] The familiar and unfamiliar forms round-trip the same bounded trees.
The unfamiliar form did not improve primary correctness. Claude's strict deficit
reversed to a one-task advantage after post-hoc format extraction (7/8 familiar,
8/8 unfamiliar); this does not identify a representation winner. For Grok, its median paired latency
increase over familiar notation was 2.41 seconds. The small sample and remote
service noise do not establish a stable performance penalty.

[inferred] Current model familiarity, serialized tree shape, tokenization and
context cost remain confounded. This is an unchanged-model representation
comparison, not language/model co-training or an encoding search winner.
No base checkpoint was trained, no tokenizer was changed, and no local
specialist was served. Advance to matched-compute training only after a larger,
untouched task set identifies a candidate worth that investment.

## Validity, reviews and reproduction

[observed] Sources, exact prompts and raw responses were retained rather than
rerunning failed answers. Codex reviewed the frozen instrument and subsequent
harness corrections; see the [original review](reviews/sol-code.md),
[delta review](reviews/sol-delta.md), and [review disposition](reviews/REVIEW.md).
Grok review requests timed out without a verdict; attempted calls are preserved
and do not count as independent approvals. The planned second-family code
review therefore remains missing coverage.

[observed] Review found harness error-path and measurement-label defects,
including aggregation after a launch/parser exception, residual child cleanup,
and malformed usage accounting. None changed this completed cohort's outcomes.
The live harness is hardened separately, with
[49 offline fault-injection checks](analysis/harness_controls.raw.json) and a
[final source manifest](reviews/final-source-manifest.json). Unknown timing or
token counts stay unknown; they are not zero. No original trial is rerun,
repaired, or removed because of these changes.

[inferred] Limits: one sample per cell; small handwritten tasks and finite
oracles; no independent experiment-author team; a large ceiling; post-hoc
format extraction; manually prepared context; no production source editing,
training, or Laser compiler. Latencies include CLI startup and remote service
time, with two simultaneous subject calls per family and an independent Grok
review running concurrently. They are descriptive observations, not isolated
inference benchmarks. Task token/timing counts exclude authoring, validation,
readiness probes and reviews; their setup cost is not an amortized speed claim.
No statistical or universal language-design win is claimed.

Recompute the original summaries without model calls:

```sh
python3 experiments/0006-learnability/raw/cohort-1/frozen-source/summarize.py experiments/0006-learnability/raw/cohort-1
python3 experiments/0006-learnability/analysis/format_sensitivity.py experiments/0006-learnability/raw/cohort-1
```

For a new cohort, freeze a new destination with `run.py prepare NEW_DIRECTORY`,
then use `run.py run NEW_DIRECTORY`. This launches paid/authenticated model
calls; it never overwrites a completed cohort. The experiment is not added to
the repository gate. `npm run check` remains the structural handoff check.
