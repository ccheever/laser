# Statement simulation: parallel proof split

[observed] The unchanged public theorem is
`Validator.Lower.FragmentV1.Simulation.statement_steps` in
[Statements.lean](../Statements.lean). Its body applies
[`statement_steps_of_cases`, SplitAssembly.lean:23](SplitAssembly.lean), which exhausts every
`Task` and `Stmt` constructor. The assembly's axiom report contains only
`propext`, `Classical.choice`, and `Quot.sound`. The public theorem still
depends on `sorryAx` through the four named lemmas below; this is a proof
handoff, not completed statement simulation.

## Contracts and independence

[observed] [Split.lean](Split.lean) defines the four selectors and obligations.
Every obligation is the original small-step conclusion, with a case selector:

```lean
∀ a ir next s, StateRel p image a ir s → ¬ FrameTransfer ir → select ir →
  step p ir = .next next → SafeTransition p a ir.state next.state →
  ∃ t, Word.Segment image s t ∧ StateRel p image a next t
```

[observed] Each implementation theorem has exactly these static premises:

```lean
(p : Program) (candidate : AllocationCandidate) (image : Image)
(h : Static p candidate image) (expressions : ExpressionCorrect p candidate image)
```

[observed] None receives an execution prefix, a successor `StateRel`, a
continuation-closure hypothesis, another case theorem, or a whole-program
simulation theorem. False-test evaluation is a source fact obtained by the
proved `loop_test_source` inversion in the assembly. Frame transfers are
excluded by the original `StatementSteps` premise.

[inferred] Keep `Split.lean` and `SplitAssembly.lean` fixed during the parallel
pass. Each row owns its directory recursively and may add helpers there;
existing Session 1 helpers are shared read-only inputs. Rows must not import
one another's implementations or `Statements.lean`. Any reusable claim needed
across rows must first have an agreed statement in `Split.lean`; there is no
such unfinished cross-row dependency in this split. These boundaries follow
the orchestrator brief, not human ratification.

## Four proof lanes

[inferred] Estimates are remaining single-agent minutes, not measured proof
times. After the optional fallthrough work below, they total 245–350
agent-minutes (the initial split estimate was 255–360).

| Owned prefix | Exact named lemma and statement location | Conclusion | Minutes |
| --- | --- | --- | --- |
| `Data/` | [`Statements.data_steps`, Data/Step.lean:15](Data/Step.lean) | `DataSteps p image` | 110–150 |
| `Fallthrough/` | [`Statements.fallthrough_steps`, Fallthrough/Step.lean:17](Fallthrough/Step.lean) | `FallthroughSteps p image` | 35–55 |
| `LoopExit/` | [`Statements.loop_exit_steps`, LoopExit/Step.lean:15](LoopExit/Step.lean) | `LoopExitSteps p image` | 55–80 |
| `Jumps/` | [`Statements.jump_steps`, Jumps/Step.lean:15](Jumps/Step.lean) | `JumpSteps p image` | 45–65 |

### Data: assignments and scalar loads/stores

[observed] `AtStatement DataStatement` selects exactly `.assign`, `.load`,
and `.store`. Source inversion is already available in
[`assign_source`, `write_effect`](Source.lean), and
[`load_allowed`, `store_allowed`](MemorySource.lean). The latter derive the
exact `AccessAllowed` event from the successful source step and
`SafeTransition`. [`initial_expression_correct`](InitialExpression.lean)
executes the first expression at the actual current PC;
[`current_expression_slice`](ControlOccurrences.lean) also exposes the store
value at depth 1. [`statement_of_occurs`](StatementExtraction.lean),
[`statement_factor`, `statement_body_run`](StatementShape.lean), and
[`isolate`](Build.lean) recover remaining recipe substreams.

[observed] [`source_access_machine`, `fieldLoad_source_value`,
`value_write_congr_at`](Memory.lean) transport source access permissions,
loaded values, and equal stores to machine memory. The already proved
[`stateRel_recordAccess`, `dataRel_accesses`](SourceRelation.lean) handle the
source-only access log. `Recipe` home/field ingredients in `Locations`,
`Homes`, `Fields`, and the located-execution rules in `Structured` are
available through the existing imports.

[inferred] Remaining premises to discharge: extract and locate all home,
address, field, and normalization instructions; preserve the depth-0 address
temporary while evaluating a store value at depth 1 using `EvaluationFrame`;
update initialized bytes; and reconstruct the complete relation after the
write. An inout write must update every alias in active and suspended frames,
using the common cell/home witness, while preserving canonical full-slot bits,
distinct storage, saved links, descriptors, constants, and unrelated memory.
Finally prove the complete control destination for `rest`, including joins,
loop markers and function end. That last proof is part of this row, not an
assumption from Fallthrough.

### Fallthrough: successful atomic erasures

[observed] `AtStatement AtomicErased` selects `.skip`, `.guard`, `.fact`,
`.invariant`, and `.checkAccess`. [`erased_source`](ErasedSource.lean) proves
that a successful source transition only pops the task. In particular,
`checkAccess` does not log a memory event. Existing extraction and label
helpers are [`statement_of_occurs`](StatementExtraction.lean),
[`statement_body_run`, `statement_root`](StatementShape.lean),
[`gatherLabels_locates`, `gatherLabels_consecutive`](Labels.lean),
[`node_unique`](NodeUniqueness.lean), and
[`source_node_unique`, `source_subtree`](SourceSubtrees.lean).

[observed] Optional work in this session proved
[`Fallthrough.statement_continuation` and `Fallthrough.function_continuation`](Fallthrough/Source.lean),
including the entire successor tail and `.endFunction`, and
[`Fallthrough.erased_shape`, `Fallthrough.resolveNode_zero`, and
`Fallthrough.erased_current_zero`](Fallthrough/Shape.lean). All five axiom
reports exclude `sorryAx`. `Fallthrough/Step.lean` now performs source
inversion and uses these facts before its sole remaining hole.

[inferred] Remaining premises to discharge: identify the resolved node for
the established source continuation, and execute the finite located path
through any enclosing conditional join branches to its entry label, including
the function-end label when the task tail is empty. A simple adjacent-label
argument covers only some destinations. Use
[`branch_at`, `relative_target`](BranchResolution.lean) and
[`control_instruction`, `dataRel_relabel`](ControlExecution.lean) when control
words intervene; use `stateRel_relabel` for zero-word destinations only after
proving `ControlContext.Current` for the entire tail. Do not assume a
head-only match is enough.

### LoopExit: false tests and break completion

[observed] `LoopExitCase.falseTest` selects a `.loopTest` with successful
`evalBool ... = .ok false`; `LoopExitCase.breakDone` selects `.loopBreak`.
[`loop_test_source`, `loop_break_source`](ControlSource.lean) give their
actual successors. [`loop_condition_prefix`](TestExpressions.lean) executes
the false condition; [`loop_test_parent`](LoopTestSource.lean) and
[`while_body_shape`](LoopBodyShape.lean) identify the enclosing loop, CBZ,
and break node. [`compareBranch_at`, `relative_target`](BranchResolution.lean)
and [`control_instruction`, `dataRel_relabel`](ControlExecution.lean) provide
located safe control execution and data preservation.

[inferred] Remaining premises to discharge: extract the exact false CBZ and
its target, then close the enclosing continuation at `rest`, including outer
joins or function end. False tests go directly to `rest`, without body rank
checks or a source `.loopBreak` step. Break completion consumes its successful
invariant check and also resumes `rest`. Prove both from their own starting
`StateRel`; do not assume the Jumps theorem or the Fallthrough theorem.

### Jumps: nearest break and continue

[observed] `AtStatement JumpStatement` selects exactly `.breakLoop` and
`.continueLoop`. [`exit_source`](ControlSource.lean) exposes the successful
`loopExit` result. `FragmentV1Exec.loopExit` scans only the current frame's
tail to the nearest `.loopNext`; break produces `.loopBreak ann :: rest`,
while continue produces `.loopHead ... (some rank) :: rest`.
[`statement_of_occurs`](StatementExtraction.lean),
[`statement_body_run`](StatementShape.lean),
[`branch_at`, `relative_target`](BranchResolution.lean), and
[`control_instruction`, `dataRel_relabel`](ControlExecution.lean) supply
recipe extraction and actual jump execution.

[inferred] Remaining premises to discharge: connect the nearest source
marker to the certificate's `exits.broken` / `exits.continued` labels; resolve
the emitted non-linking branch; retain the source rank ghost, complete tail,
and all data components; and prove `ControlContext.Current` at the selected
break marker or header. Respect the certificate's existing
`loopPreparationsSupported` restriction. Break-invariant completion is a
later source step and is not assumed here.

## Already discharged in assembly

[observed] [SplitAssembly.lean](SplitAssembly.lean) directly uses
`seq_entry`, `ite_entry`, `while_entry`, `loop_head_entry`, `loop_next_entry`,
`branch_entry` (both choices), and `loop_body_entry` (true test). It derives
their exact successor configurations from the source step. Executable lane
loads/stores contradict `lane_statement_impossible`; empty tasks, calls and
returns contradict `¬ FrameTransfer`. No residual catch-all case is admitted.

## Interface requests

[observed] None needed to state or prove the split assembly. No shared
contract, public interface, frozen IR, or out-of-prefix file was changed.

## Session milestones

[observed] UTC timestamps come from `date -u`. One agent; cumulative
agent-minutes equal elapsed wall-clock minutes. Start: `2026-10-25T16:09:53Z`.
Split stated: `2026-10-25T16:12:33Z` (2.67 minutes). Assembly built and axiom
report checked: `2026-10-25T16:14:15Z` (4.37 minutes). `SPLIT.md` written:
`2026-10-25T16:15:56Z` (6.05 minutes). Optional fallthrough helpers and their
use in `fallthrough_steps` built by `2026-10-25T16:22:16Z` (12.38 minutes).
Final command results and the end timestamp are in the session report.

## Verification

[observed] Scoped builds passed for `Simulation.Statements` (725 Lake jobs)
and downstream `Simulation.Assembly` (1,103 jobs). The latter's `finite_run`
still reports only the three standard axioms. `compileSimulation` retains
the expected open simulation dependencies.

[observed] A temporary Lean elaborator audit inspected the public theorem's
actual proof constants: it directly uses the case assembly and all four
named split lemmas, does not directly use `sorryAx`, and every other direct
dependency excludes `sorryAx` transitively. The same audit checked the
assembly and all five optional helpers for absence of `sorryAx`; it passed.
No permanent gate or test infrastructure was added.

[observed] `npm run check` passed after the initial split (22/22 caps
regressions, issue formatting, and 127 LLP documents with zero errors).
The final rerun is recorded in the session report. `git diff --check` and an
explicit check of all ten changed/new files passed for ownership, whitespace,
and the 1,500-line source cap. New files are intentionally untracked under
the lane's no-staging instruction; the orchestrator must rerun checks after
staging them.
