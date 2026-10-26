# R4 checkpoint: raw ingress closed; terminal split

[inferred] Lane sc-s4hr4. Governing context: LLP 0002.003 §11.5, §11.7,
§11.8, `showcase/SEARCH.md`, `showcase/LOWERING.md`, and
`validator/Validator/Lower/FragmentV1/S4HOMES-SPLIT.md`. Foundation is empty.
This is the requested lane report, not a new tracker or an accepted S4 artifact.

[observed] **Ingress is closed. Terminal and the full boundary are not closed.**
`R4.ingress` proves the exact raw-entry statement for every successful
`(compiler nozeroWide).compile_with p candidate`, with arbitrary backing bytes
in undefined homes. `R4.terminal_of_rows` and
`R4.boundary_correct_of_terminal_rows` are admission-free assemblies over the
two explicit terminal rows below. `R4.boundary_correct` instantiates those rows
and therefore still reaches `sorryAx`.

## Integration

[inferred] The orchestrator should add this import to `S4Homes/Attempt.lean`:

```lean
import S4Homes.R4Boundary
```

[observed] Exact one-line replacement for R4's `sorry`:

```lean
  exact R4.boundary_correct p candidate image compiled homes
```

[observed] A temporary Lean module imported both modules and checked this
expression against **Attempt's original** `IngressCorrect p image ∧
TerminalCorrect p image`, without modifying Attempt. The two local predicate
aliases in R4Boundary are definitionally equal to the public ones. There is
no import cycle: R4Boundary does not import Attempt.

## Closed work and S3 reuse

[observed] Raw ingress: `ingress_syntax`, `preparation_prefix`,
`preparation_bindingRel`, `preparation_descriptorRel`, `preparation_saves`,
`entry_stateRel_of_private`, and `ingress` are proved. Compiler inversion follows
the actual configured emitter through its checked-image wrappers, symbolic
lowering, resolver, concrete layout and root-node retention. The preparation
is precisely S3's ingress capture/descriptors followed by parameter reloads;
it contains neither a zeroing constant nor nonparameter zero stores.

[observed] Defined-only representation: `PrivateEntry` and the StateRel assembly
drop unconditional HomeStorage. Defined cells still satisfy the unchanged
BindingRel, including initialized full slots and canonical values for the two
scalar ABI parameters. S3's `entryStart_value_origin` is reused to prove that
all other fresh cells are undefined; no machine bytes are required for them.

[observed] Terminal components: public observation transport, root identification
and metadata recovery, private result-store framing, three-result preparation,
internal return jump, compact egress location/safety, ABI restoration and every
MachineCompletion monitor are proved over S4's weaker relation. These include
`terminal_context`, `root_data_transport`, `result_store_data`, `return_results`,
`terminal_return_plan`, `egress_completion_from_results`, and `terminal_of_rows`.
Expression evaluation and exact return syntax remain explicit premises where
needed; these results do not assert unconditional terminal correctness.

[observed] Direct S3 reuse includes `entryStart_shape`, `entryStart_frameShape`,
`entryStart_cellShape`, `entryStart_constants`, `entryStart_value_origin`,
`observable_step`, `evalList_three`, the compact load/store/initialization and
capture laws, descriptor recipes, freeze-region preservation, observation
congruence, result-value framing, egress register/memory/initialization/
observation laws, `abi_of_restored`, and Word's encoded path/prefix/completion
monitors. ContextAt and EvaluationFrame are the original S3 definitions.

[inferred] S3's monolithic entry_stateRel/terminal_completion cannot be applied
unchanged: their relation demands unconditional HomeStorage, and their Static
requires a certificate for the old zeroing/narrow recipes. The adapted proofs
retain the unchanged lemmas and change the relation/preparation boundaries.
Additional syntax ports are needed because S3's independent certificate Item,
BuildState and Context are distinct Lean types from the actual allocator
builder. The new syntax layer proves actual compiler equations rather than
assuming S3's certificate for S4.

## Open sub-rows and revised estimate

[observed] Exactly two new theorem bodies contain `sorry`, both in
`Terminal.lean`; they are the explicitly authorized split checkpoint:

```lean
theorem terminal_syntax (p : Program) (candidate : AllocationCandidate) (image : Image)
    (compiled : (compiler nozeroWide).compile_with p candidate = .ok image) :
    TerminalSyntaxCorrect p image := by
  sorry

theorem terminal_expressions (p : Program) (candidate : AllocationCandidate) (image : Image)
    (compiled : (compiler nozeroWide).compile_with p candidate = .ok image)
    (homes : HomeLaws) : ExpressionCorrect p candidate image := by
  sorry
```

[observed] `TerminalSyntaxCorrect p image` is precisely: for every related
`a ir s` with `ir.callers = []`, node in `image.nodes` for `ir.frame.function`
whose source is `.statement (.ret [e0,e1,e2])`, and PC at that node's start,
there exist a `Certificate.Context` and `ReturnPlan image ctx e0 e1 e2` with
`ContextAt p image ir ctx` and PC at `plan.b0`. ReturnPlan lists the three actual
S4 expression slices, all three full-width result-store slices and offsets,
the resolved return branch, and the compact egress slice. This is syntax-only;
it assumes no source or machine execution completion.

[observed] `ExpressionCorrect` is defined in `ReturnSyntax.lean`: for every
context, depth, expression and successful source eval, a related machine
state at that actual S4 expression slice has a safe located segment returning
valueBits in x0, reaches the slice end, preserves S4 DataRel and S3's
EvaluationFrame, and preserves all older evaluation slots and their
initialization bits. Its slice runs the S4 builder at nozeroWide and uses the
actual allocator gather/resolve functions, not S3's narrow certificate builder.

[inferred] Remaining estimates: terminal_syntax **45–90 lane-minutes**, primarily
transporting S3's return-node tracking, isolated expression slices and resolved
root-egress extraction through the now-proved actual-builder layer;
terminal_expressions **90–180 lane-minutes**, or much less if R3 exposes its
wide expression correctness theorem with the same footprint. Integration and
rechecks **10–20 minutes**. Total **145–290 lane-minutes**. These are estimates,
not a claim that the boundary proof is finished. The checkpoint is handed off
before the one-hour checkpoint; neither the one-hour nor two-hour deadline was
reached, so no later checkpoint timestamp is fabricated.

## Interface requests

[observed] **No shared-definition change is required.** None of Attempt,
Relation, Statements, Compiler, Symbolic, Homes, or either lakefile was edited.

[inferred] R3 can avoid duplicate expression work by exposing a theorem whose
conclusion is `R4.ExpressionCorrect p candidate image` (or an equivalent
predicate), as defined in ReturnSyntax.lean. This is a proof-interface request,
not a requested modification to the six protected shared files. The closed
terminal assembly can consume that theorem directly and eliminate
terminal_expressions. The other remaining row is pure compiler syntax.

## Decisions beyond the brief

[inferred] Keep the new proof entirely under `S4Homes/R4/`, with the importable
assembly `S4Homes/R4Boundary.lean`. Keep proof APIs independent of Attempt and
check their definitional compatibility in a temporary file.

[inferred] Reuse S3 ContextAt, EvaluationFrame, EntryHomes and physical recipes;
project metadata between the S4 context and the certificate context. Port the
non-polymorphic relation/syntax proof boundaries locally instead of changing
any audited S3 source or protected S4 definition.

[inferred] Add an admission-free conditional terminal/boundary assembly as well
as the requested assembly over named admitted rows. Retain terminal syntax and
expression correctness as two distinct obligations. Do not claim a closed S4
headline, accepted image, new receipt, timing, or performance result.

## Files and verification

[observed] All changes are new files: the Lean modules listed below and this
report. Existing tracked sources, frozen IR, S3 image/receipt and package
configuration are unchanged. No index, commit, stash, checkout/reset, push,
remote command, subagent, detached process or monitor script was used.

[observed] 45 Lean files, 4360 lines total; maximum 345 lines in one source.

- `S4Homes/R4/CompilerFacts.lean`
- `S4Homes/R4/DescriptorInitialized.lean`
- `S4Homes/R4/DescriptorSeparation.lean`
- `S4Homes/R4/DescriptorValues.lean`
- `S4Homes/R4/Descriptors.lean`
- `S4Homes/R4/Egress.lean`
- `S4Homes/R4/EgressLocation.lean`
- `S4Homes/R4/EntryBindings.lean`
- `S4Homes/R4/EntryBounds.lean`
- `S4Homes/R4/EntryCaptures.lean`
- `S4Homes/R4/EntryControl.lean`
- `S4Homes/R4/EntryDescriptorBases.lean`
- `S4Homes/R4/EntryExecution.lean`
- `S4Homes/R4/EntryParameters.lean`
- `S4Homes/R4/EntryPreservation.lean`
- `S4Homes/R4/EntryRegisters.lean`
- `S4Homes/R4/EntrySaves.lean`
- `S4Homes/R4/EntryState.lean`
- `S4Homes/R4/EntrySyntax.lean`
- `S4Homes/R4/EvaluationResults.lean`
- `S4Homes/R4/Ingress.lean`
- `S4Homes/R4/IngressSyntax.lean`
- `S4Homes/R4/Observation.lean`
- `S4Homes/R4/PublicFrame.lean`
- `S4Homes/R4/ResultBytes.lean`
- `S4Homes/R4/ResultStore.lean`
- `S4Homes/R4/ReturnJump.lean`
- `S4Homes/R4/ReturnSyntax.lean`
- `S4Homes/R4/ReturnValues.lean`
- `S4Homes/R4/RootTransport.lean`
- `S4Homes/R4/Runtime.lean`
- `S4Homes/R4/SyntaxAction.lean`
- `S4Homes/R4/SyntaxBuilder.lean`
- `S4Homes/R4/SyntaxCompiler.lean`
- `S4Homes/R4/SyntaxContext.lean`
- `S4Homes/R4/SyntaxExpressionBuilder.lean`
- `S4Homes/R4/SyntaxFunction.lean`
- `S4Homes/R4/SyntaxPrologue.lean`
- `S4Homes/R4/SyntaxResolution.lean`
- `S4Homes/R4/SyntaxStatementBuilder.lean`
- `S4Homes/R4/SyntaxStatementRoot.lean`
- `S4Homes/R4/Terminal.lean`
- `S4Homes/R4/TerminalContext.lean`
- `S4Homes/R4/TerminalReturn.lean`
- `S4Homes/R4Boundary.lean`

[observed] Verification results follow.

[observed] Targeted verification commands (all Lake commands ran from
`validator-s4homes/`, with `LEAN_NUM_THREADS=1`; `-q` hides replayed info):

| Command | Result |
|---|---|
| `lake build S4Homes.R4.Runtime S4Homes.R4.Observation` | Pass, 505 jobs. First invocation at repository root failed because that root has no Lake configuration; rerun in the sibling package passed. |
| `lake build -q S4Homes.R4.EntryBounds S4Homes.R4.EntryControl` | Pass; a preceding shell-generation attempt used the package-relative path from the wrong working directory and yielded missing-file errors, then was corrected. |
| `lake build -q S4Homes.R4.EntryExecution S4Homes.R4.Egress` | Pass. |
| `lake build -q S4Homes.R4.EntryState` | Initial failure from one retained S3 certificate-field projection; corrected to the S4 entry-offset witness and rebuilt through Descriptors. |
| `lake build -q S4Homes.R4.Descriptors` | Pass after qualifying an ambiguous `reload` in a local transparency attribute. |
| `lake build -q S4Homes.R4.CompilerFacts` | Pass after fixing dependent case-split equalities and explicitly reducing Except throws. |
| `lake build -q S4Homes.R4.Ingress` | Pass first as a split, then with ingress_syntax proved; final ingress closure admission-free. |
| `lake build -q S4Homes.R4.TerminalReturn` | Pass after adapting the allocator BuildState/Item/resolver types, qualifying Context, and adapting codeSlice_located to S4 DataRel. |
| `lake build -q S4Homes.R4Boundary` | Pass, both initial split and final conditional-assembly versions; the full instantiated boundary correctly retains sorryAx. |
| `lake build -q S4Homes.R4.SyntaxAction` | Pass, including growing expression/statement/call syntax. |
| `lake build -q S4Homes.R4.SyntaxCompiler` | Pass after fixing bind inversion and the private layout lookup's explicit type. |
| `lake build -q S4Homes.R4.SyntaxPrologue` | Initial lookup/metadata matching failures; fixed with explicit S3-to-allocator lookup equalities and qualified reload. Final build passes. |
| `lake build -q S4Homes.R4.SyntaxPrologue S4Homes.R4.SyntaxCompiler` | Exposed the remaining metadata lookup/type errors above; both subsequently pass. |
| `lake build -q S4Homes.R4.SyntaxFunction` | Pass after simplifying the metadata projection in preparation_recipe. |
| `lake build -q S4Homes.R4.SyntaxFunction S4Homes.R4.SyntaxCompiler` | Pass for Compiler; exposed the preparation metadata mismatch above, then corrected. |
| `lake build -q S4Homes.R4.SyntaxResolution` | Initial allocator Item qualification/reserved identifier errors; then exposed a redundant local itemBytes definition. Fixed by using the allocator definition. Final build passes. |
| `lake build -q S4Homes.R4.SyntaxContext` | Pass after replacing a case-rewritten root lookup premise with reflexivity. |
| `lake build -q S4Homes.R4.IngressSyntax` | Pass, including the full compiler-to-preparation/root-node extraction. |
| `lake env lean /tmp/sc-s4hr4-audit.lean` | Pass: exact Attempt-row type compatibility; 377 public theorems audited, 373 admission-free and exactly four expected admitted closures. Initial temporary audit used reserved identifier `prefix`; corrected. Extending the temporary audit exposed an ambiguous `Name`; qualified as `Lean.Name` before its final run. |
| `python3 -I showcase/lexer/arm-d/check_literal.py` (repository root) | Pass: unchanged 17,785 words / 71,140 bytes, SHA-256 `af972a8a11b41b749a3e1d48ffbc914c55ba2e3758b9de1dc07544c9f3bee9f9`. |
| `npm run check` (repository root) | Pass: 22/22 cap regressions; issue format passes; 127 LLP docs / 2,176 refs / 4,179 files, zero errors; 4.68 s. Files remain untracked per lane rules; orchestrator must rerun after staging. |
| `git diff --check` | Pass. |
| Temporary Python new-source line-cap/whitespace check | Pass: all 45 new Lean files, zero errors; max 345 lines. |
| `git diff --exit-code -- validator showcase/lexer/fragment/ir` plus all six protected S4 files and lakefile | Pass: no changes to any of them. |

[observed] Memory discipline: every build was foreground in its tool shell;
only one Lake command was active at a time. `ps -o pid,ppid,rss,command -p $$`
was denied by the sandbox (`operation not permitted`), so no measured RSS claim
is made. The new targeted elaborations completed in seconds. No detached
session or raw monitor was used; no process needed termination during proof.

[observed] Final default builds:

| Command | Result |
|---|---|
| `LEAN_NUM_THREADS=1 lake build` in `validator/` | Pass, 4,394 jobs; S3 exact admission audit **0**; 26,632 reachable declarations with no project overrides; 127 owned declarations with no direct admissions or added axioms; 1,501 kernel-source files checked; 8 literal identity theorems. |
| `LEAN_NUM_THREADS=1 lake build` in `validator-s4homes/` | Pass, 3,149 jobs; unchanged default Attempt remains an explicitly admitted S4 attempt. |
| `LEAN_NUM_THREADS=1 lake env lean /tmp/sc-s4hr4-audit.lean` with direct-admission inventory added | Pass: exactly the two named terminal leaves; 377 public R4 theorem closures checked, 373 admission-free and four expected admitted closures. |

[observed] Ingress, terminal_of_rows and boundary_correct_of_terminal_rows report
only `propext`, `Classical.choice`, `Quot.sound`. The instantiated R4 boundary
reports those plus `sorryAx`, exactly as its two terminal leaves require. No
S4 acceptance/zero-admission claim is made.

## Milestones (UTC from date -u)

| Milestone | Timestamp |
|---|---|
| Start | `2026-10-25T21:51:48Z` |
| Ingress initially split, complete semantic assembly built | `2026-10-25T21:57:39Z` |
| Terminal split, result/egress assembly built | `2026-10-25T21:59:07Z` |
| Ingress closed, actual compiler syntax and final ingress build verified | `2026-10-25T22:06:41Z` |
| Final admission inventory and compatibility check passed | `2026-10-25T22:13:28Z` |

[observed] Proof work stopped before the one-hour checkpoint. Closed/open goals
and revised estimates are recorded above.

[observed] Final `npm run check` after writing this report passed: 22/22 cap
regressions, issue format passes, 127 LLP documents / 2,176 references / 4,180
files, zero errors, 4.58 s. Final `git diff --check` and the temporary new-file
cap/whitespace check passed (45 Lean sources plus this report, zero errors).

[observed] **End/handoff: `2026-10-25T22:14:14Z`** (`date -u`). Total wall clock
from start: 22 minutes 26 seconds. No one-hour or two-hour checkpoint was reached.
