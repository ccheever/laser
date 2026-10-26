# R3 atomicWide call entry and return resumption

[observed] Resumption lane `sc-s4qcall`, round 2. This directory was already
untracked at session start. All 81 surviving Lean modules are retained;
10 were repaired, and the duplicate return writer proof now reexports the
call-entry writer laws. No tracked file, shared interface, frozen IR, literal,
compiler, relation or assembly file was changed. No staging or commit was run.

## Governing context

[observed] Foundation is empty. The governing current/Draft document is
[LLP 0002.003](../../../../llp/0002.003-validated-native-backend.rfc.md),
§11.5, §11.7 and §11.8; the implemented boundary and search constraints are in
[LOWERING.md](../../../../showcase/LOWERING.md) and
[SEARCH.md](../../../../showcase/SEARCH.md). The precise requested rows are in
[RECIPE-SPLIT.md](../../RECIPE-SPLIT.md). Scope is only the two call rows and
new modules under `S4Homes/Recipe/`. The frozen S2 specification and the
proved S3/nozeroWide packages remain intact. No documentation hand-off needed.

## Closed statements

[observed] Both exact row predicates from `R3/Contracts.lean` are closed with
the requested recipe assumptions. Namespace below is
`Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows`:

```lean
theorem call_entry (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Recipe.Static atomicWide p candidate image) (homes : HomeLaws)
    (expressions : Recipe.ExpressionCorrect atomicWide p image) :
    R3.CallEntryCorrect p image

theorem return_resume (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Recipe.Static atomicWide p candidate image) (homes : HomeLaws) :
    R3.ReturnResumeCorrect p image
```

[observed] Both public theorem closures have exactly `propext`,
`Classical.choice`, `Quot.sound`. A temporary Lean audit checked all 1,196
declarations owned by these modules: zero admissions, added axioms or
executable overrides, with no other axioms anywhere in their closures.
There are 80 declaration-owning modules: `ReturnResume/Build.lean` reexports
existing declarations rather than creating new ones.

[observed] The proofs transport the matching proved nozeroWide call/return
rows. Home reads and writes erase `atomicWide` options through
`Recipe/Transport.lean`. Source preparation, spills, descriptor/inout setup,
link storage, caller reactivation, result copying, and the defined-only
relation retain the proved protocol. The actual `recipeExpression` writer,
node, call-metadata and label facts account for direct-to-x1 RHS leaves.

## Interface requests

[observed] No shared supporting lemma or invariant change is required.
The orchestrator should import:

```lean
import S4Homes.Recipe.CallRows.CallEntry
import S4Homes.Recipe.CallRows.ReturnResume
```

[observed] In the final `Recipe.Rows atomicWide p candidate image` constructor,
where `static : Recipe.Static atomicWide p candidate image` and
`homes : HomeLaws`, discharge exactly these two fields:

```lean
callEntry := CallRows.call_entry p candidate image static homes
returnResume := CallRows.return_resume p candidate image static homes
```

[observed] A complete temporary constructor with all eleven other fields as
explicit arguments typechecked, without either call row as a premise:
`lake env lean /tmp/sc-s4qcall-assembly.lean`. For the concrete image, obtain
`static` with `Recipe.static_of_compile atomicWide lexerS3 lexerAllocation
Recipe.lexerImage Recipe.lexer_compiles`, and use `home_laws` for `homes`.
Shared assembly/row records are deliberately left for the orchestrator, as
required by the lane fence. The unconditional atomicWide headline still
requires the other lanes' rows; no claim of closing those is made.

## Verification

[observed] Commands ran from `validator-s4homes/` except where indicated.
Build job counts include warm dependencies.

| Command | Result |
|---|---|
| `lake build S4Homes.Recipe.CallRows.CallEntry S4Homes.Recipe.CallRows.ReturnResume` | Initial resumed build exposed stale names, missing option dispatch reduction, ambiguous aliases and old binary writer shapes; interrupted (exit 130) after diagnostics. |
| `lake build S4Homes.Recipe.CallRows.OperandShape` | Pass, 1,383 jobs, after factoring binary shape and reassociating binds. One initial invocation from repo root failed because it has no Lake configuration. |
| `lake build S4Homes.Recipe.CallRows.CallEntry.Tail` | Pass, 1,386 jobs. |
| `python3 /tmp/sc-s4qcall-build.py S4Homes.Recipe.CallRows.CallEntry S4Homes.Recipe.CallRows.ReturnResume` | Pass, 81/81 sequential module builds. The script runs `lake build <Module>` once for each local module in dependency order. |
| `lake build S4Homes.Recipe.CallRows.CallEntry` (inside sequential driver) | Pass, 1,436 jobs; public axiom report has only standard three. |
| `lake build S4Homes.Recipe.CallRows.ReturnResume` (inside sequential driver) | Pass, 1,487 jobs; public axiom report has only standard three. |
| `lake env lean /tmp/sc-s4qcall-audit.lean` | Pass after temporary namespace/quotation corrections; exact field types and 1,196 declaration closures checked. |
| `lake env lean /tmp/sc-s4qcall-assembly.lean` | Pass; complete Rows constructor without either call-row premise. |
| `lake build` | Pass, 4,622 jobs; default S4 gate: 0 admissions, 78 owned declarations, 27,564 reachable declarations, no overrides, 2,199 source files checked. |
| `lake build` (`validator/`) | Pass, 4,394 jobs; default S3 gate: 0 admissions, 127 owned declarations, 26,632 reachable declarations, no overrides, 1,501 source files checked. |
| Python line/reference assertions | Pass, 81/81 modules have LLP 0002.003 refs; largest source 459 lines, all below 1,500; total 11,682 Lean lines. |
| `npm run check` (repo root) | Pass, 22/22 regression tests; issue format pass; 127 LLP docs / 2,830 refs / 4,716 tracked files, 0 errors, 0 unchecked, 6.76 seconds. |

[observed] `npm run check` only sees tracked files. Lane instructions prohibit
`git add`; the orchestrator must stage these files and rerun it. Direct Lean
builds and the temporary declaration audit covered the new modules.

[observed] Every Lake/Lean command ran in the foreground, with no detached
process. The first aggregate build allowed Lake parallelism; it was stopped.
Subsequent local builds were ordered so each new module's dependencies were
warm before starting it. `ps` is denied by the sandbox, so no RSS reading is
claimed. Individual repaired modules completed in seconds; no memory event
was observed. There were no subagents or remote commands.

## Decisions and remaining work

[inferred] Lane-local choices beyond the brief: keep the surviving namespace
and module split; factor `rhsAction`, `binarySuffix` and their exact emitter
equation to control syntax expansion; reuse that equation for writer, node,
call-metadata and reference-scope proofs; replace the duplicate return writer
implementation with call-entry reexports. These are syntax-proof organization
choices, not a compiler or specification change.

[observed] No open proof goal remains for either requested row. Shared final
assembly integration and staging are assigned to the orchestrator. No benchmark,
held-out input, or additional S4 row was touched.

## UTC milestones

[observed] Start, `date -u`: `2026-10-26T02:08:49Z`.
Call-entry public theorem built by `2026-10-26T02:15:06Z`.
Both rows and 81/81 modules built by `2026-10-26T02:16:15Z`.
S4 default gate completed by `2026-10-26T02:17:56Z`.
S3 default gate completed by `2026-10-26T02:20:31Z`.
End, `date -u`: `2026-10-26T02:20:31Z`.
The one-hour checkpoint (`03:08:49Z`) was not reached; both goals were closed
well before it, so no revised proof estimate is needed.

## Files

[observed] All files below are new relative to the branch, and were present
as untracked files at resumption. Repairs in this session were limited to
`OperandShape`, `CallEntry/{Tail,Nodes,ExpressionScope,Resolution}`,
`ReturnResume/{Build,Metadata,Context,Complete}`, and `ReturnResumeRuntime`.
The list contains 81 Lean modules; this requested note is the sole additional
file created during resumption. Paths are relative to this directory:

```text
CallEntry.lean
CallEntry/Activate.lean
CallEntry/ArgumentCases.lean
CallEntry/ArgumentWindows.lean
CallEntry/BorrowInputs.lean
CallEntry/Branch.lean
CallEntry/Buffer.lean
CallEntry/BufferPart.lean
CallEntry/Builder.lean
CallEntry/CallWindows.lean
CallEntry/CalleeMemory.lean
CallEntry/Complete.lean
CallEntry/Descriptors.lean
CallEntry/ExpressionScope.lean
CallEntry/ExpressionWindow.lean
CallEntry/FunctionOrigin.lean
CallEntry/Ingress.lean
CallEntry/InoutLoop.lean
CallEntry/InoutPrepared.lean
CallEntry/InoutSetup.lean
CallEntry/LocalLabels.lean
CallEntry/Located.lean
CallEntry/MemoryFrame.lean
CallEntry/Nodes.lean
CallEntry/Origin.lean
CallEntry/ParameterLoad.lean
CallEntry/ParameterLoop.lean
CallEntry/Pointer.lean
CallEntry/Preparation.lean
CallEntry/Private.lean
CallEntry/PrivateStore.lean
CallEntry/Prologue.lean
CallEntry/Push.lean
CallEntry/Ready.lean
CallEntry/Resolution.lean
CallEntry/RootNode.lean
CallEntry/SetupComplete.lean
CallEntry/Site.lean
CallEntry/Source.lean
CallEntry/Spill.lean
CallEntry/SpillExecution.lean
CallEntry/SpillFrame.lean
CallEntry/SpillRecipe.lean
CallEntry/StatementOrigin.lean
CallEntry/Static.lean
CallEntry/StoreRegister.lean
CallEntry/Syntax.lean
CallEntry/Tail.lean
CallEntry/Transfer.lean
CallEntry/Value.lean
CallEntry/Window.lean
Contracts.lean
HomeRead.lean
OperandShape.lean
ReturnResume.lean
ReturnResume/Build.lean
ReturnResume/CallKeys.lean
ReturnResume/CellData.lean
ReturnResume/Cells.lean
ReturnResume/Complete.lean
ReturnResume/Context.lean
ReturnResume/Copies.lean
ReturnResume/CopyCode.lean
ReturnResume/CopyEffect.lean
ReturnResume/CopyRecipe.lean
ReturnResume/CopyStep.lean
ReturnResume/FlowCall.lean
ReturnResume/FlowConditional.lean
ReturnResume/FlowCorrect.lean
ReturnResume/FlowFunction.lean
ReturnResume/FlowHeader.lean
ReturnResume/FlowLoop.lean
ReturnResume/FlowNodes.lean
ReturnResume/FlowSlice.lean
ReturnResume/ImageKeys.lean
ReturnResume/JumpRoute.lean
ReturnResume/Metadata.lean
ReturnResume/Nodes.lean
ReturnResume/Reload.lean
ReturnResume/Resolve.lean
ReturnResumeRuntime.lean
```
