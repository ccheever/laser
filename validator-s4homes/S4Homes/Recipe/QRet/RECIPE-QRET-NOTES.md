# Recipe R3 return and loop-exit rows

[observed] Resumed lane `sc-s4qret` at `2026-10-26T02:21:19Z` after the
service-capacity interruption described in the brief. The preserved sources
under this directory were continued. All changes are new files under
`S4Homes/Recipe/QRet/`; no tracked source, shared assembly, frozen IR, receipt,
image, lakefile or index was changed. No commit was made.

[observed] Governing sources: `S4Homes/RECIPE-SPLIT.md`, the current proved
`S4Homes/R3/` implementations (the older `R3-SPLIT.md` is a historical
checkpoint), `S4Homes/R4/Terminal.lean`, LLP 0002.003 sections 11.5, 11.7 and
11.8, `showcase/SEARCH.md` and `showcase/LOWERING.md`. Foundation is empty;
the governing design remains Draft/current. This is a proof-row delivery,
not an unconditional refinement or a new accepted image.

## Closed statements

[observed] Names below are in
`Validator.Lower.FragmentV1.S4Homes.Recipe.QRet`. `Static`, `ContextAt` and
`ExpressionCorrect` abbreviate the corresponding `Recipe` definitions at
`atomicWide`; `ExpressionSlice` is exactly `Recipe.ExpressionSlice`.

```lean
explicit_return (p : Program) (candidate : AllocationCandidate) (image : Image)
  (h : Recipe.Static atomicWide p candidate image) (homes : HomeLaws) :
  Recipe.ExpressionCorrect atomicWide p image → R3.ExplicitReturnCorrect p image

implicit_return (p : Program) (candidate : AllocationCandidate) (image : Image)
  (h : Recipe.Static atomicWide p candidate image) (homes : HomeLaws) :
  R3.ImplicitReturnCorrect p image

loop_exit (p : Program) (candidate : AllocationCandidate) (image : Image)
  (h : Recipe.Static atomicWide p candidate image) (homes : HomeLaws) :
  Recipe.ExpressionCorrect atomicWide p image → R3.LoopExitSteps p image
```

[observed] These are the existing option-independent R3 predicates, without
weaker postconditions or new runtime premises. The loop row covers both
false tests and successful break completion. Expression correctness remains
the premise required by the recipe split; this lane does not close that row.
The static premise follows from successful configured compilation by
`Recipe.static_of_compile atomicWide`.

[observed] The source is a syntax port of the proved `nozeroWide` rows and
their support modules. Source inversion, result-store and memory framing,
saved-link ownership, scalar operator suffixes, PC-only execution and source
continuations are retained. Actual compiler runs now use `recipeProgram`,
`recipeFunction`, `recipeStatement`, `recipeCall` and `recipeExpression`.
`Recipe.Transport`, the closed operand syntax, configured function extraction
and resolver transport remain shared imports. No operand arithmetic or
machine semantics was re-proved for the new recipe.

[inferred] Local implementation choices beyond the brief: retain the
preserved `QRet` namespace and bounded module split; factor a generic
`binary_recipe` equation plus metadata-preservation leaves to avoid expanding
every operand/operator combination in each syntax induction; add
`rows_of_remaining` as a checked integration constructor. These are lane
choices under the orchestrator's brief, not human ratifications.

## Interface requests

[observed] No shared interface change is needed. Import:

```lean
import S4Homes.Recipe.QRet.Assembly
```

[observed] When constructing `Recipe.Rows atomicWide p candidate image`,
the exact three field replacements are:

```lean
explicitReturn := QRet.explicit_return p candidate image h home_laws
implicitReturn := QRet.implicit_return p candidate image h home_laws
loopExit := QRet.loop_exit p candidate image h home_laws
```

[observed] Alternatively, the checked constructor removes these three
hypotheses from its interface:

```lean
QRet.rows_of_remaining p candidate image h home_laws
  expressions callEntry returnResume data fallthrough jumps structural tests
  entrySyntax terminal
```

[observed] Its result is exactly `Recipe.Rows atomicWide p candidate image`.
Supply `h := Recipe.static_of_compile atomicWide p candidate image compiled`.
The orchestrator can pass the result directly to the existing headline
assembly. Ten fields remain explicit: expressions, call entry, return resume,
data, fallthrough, jumps, structural control, tests, entry syntax and terminal
completion. The generic shared `Recipe.Rows` definition was not edited.

## Files

[observed] The delivery contains 35 Lean modules, 6,310 lines total, maximum
507 lines in one file; all are under this directory:

- Shared recipe syntax and extraction: `Contracts`, `OperandAction`,
  `RowTail`, `RowReferences`, `RowResolution`, `RowWindow`, `RowStream`,
  `RowContains`, `RowExtraction`, `RowNodes`.
- Implicit return: `EndLabels`, `ImplicitLocation`, `ImplicitReturn`.
- Explicit return: `ReturnMemory`, `ReturnEvaluate`, `ReturnTrace`,
  `ReturnTraceStatements`, `ReturnTraceFunctions`, `ReturnSlices`,
  `ReturnMetadata`, `ReturnBranch`, `ExplicitReturn`.
- Loop exit: `LoopResolution`, `LoopPath`, `LoopShape`, `LoopViews`,
  `LoopLayout`, `LoopNodes`, `LoopContinuation`, `LoopFunction`, `LoopResume`,
  `LoopFalseTest`, `LoopCases`, `LoopExit`.
- Integration: `Assembly`.

[observed] The first 34 modules were preserved from the interrupted session;
`Assembly.lean` and this report were added during resumption. Modified
preserved modules were repaired as required by their builds.

## Verification

[observed] All Lake/Lean commands ran in the foreground with
`LEAN_NUM_THREADS=1`. A temporary serial driver built new modules in import
order, launching one Lake/Lean operation at a time and sampling the owned
process tree through macOS libproc. `ps` was denied by the sandbox. No clean,
cache deletion, detached build, remote command or subagent was used.

[observed] Verification commands and results, with `V = validator-s4homes/`:

| Command | Result |
|---|---|
| `lake build S4Homes.Recipe.QRet.OperandAction` in V | Initial development failure; final factored equation builds. |
| `python3 /tmp/s4qret-build.py S4Homes.Recipe.QRet.ImplicitReturn` | Pass; implicit return and its dependency cone. |
| `python3 /tmp/s4qret-build.py S4Homes.Recipe.QRet.ExplicitReturn S4Homes.Recipe.QRet.LoopExit` | Development runs closed explicit return, then stopped at the loop-continuation constructor typo. The final Assembly invocation below closes both targets. |
| `python3 /tmp/s4qret-build.py S4Homes.Recipe.QRet.Assembly` | Pass; all 35 lane modules have successful targeted builds. |
| `lake env lean /tmp/s4qret-audit.lean` in V | Pass: 605 theorem closures in 35 modules, including private helpers; zero admissions or extra axioms. Exact compilation-only interfaces for all three rows typecheck. Each row and `rows_of_remaining` has exactly `propext`, `Classical.choice`, `Quot.sound`. |
| Default `lake build` in V | Pass, 4,622 jobs, including `S4Homes.Axioms` and the literal pins. |
| Default `lake build` in `validator/` | Pass, 4,394 jobs, including `Validator.S3.Axioms`; 191.64 seconds. |
| `npm run check` at repo root | Pass: 22/22 caps regressions; issue format; 127 LLP docs / 2,784 refs / 4,670 tracked files; zero errors or unchecked refs, 5.31 seconds. |
| `python3 -I showcase/lexer/arm-d/check_literal.py` | Pass: unchanged 17,785 words / 71,140 bytes; SHA-256 `af972a8a11b41b749a3e1d48ffbc914c55ba2e3758b9de1dc07544c9f3bee9f9`. |
| `git diff --check`; `git diff --exit-code -- validator showcase/lexer/fragment/ir` | Pass; no tracked changes and frozen trees untouched. |
| Python assertions over all new Lean sources | Pass: 35 modules under the line cap, no trailing whitespace, terminal newlines, and no `sorry`, added `axiom`, `native_decide`, `implemented_by` or `extern`. |

[observed] The serial driver executes `lake --log-level=error build MODULE`
for each module. Exact commands, exit codes, UTC times and sampled resident
memory are in `/tmp/s4qret-build/records.jsonl`; per-module logs are beside it.
The gate log is `/tmp/s4qret-npm-check.log`. These are local verification
artifacts, not new repository checks. The final default S3 result and end
timestamp are recorded below.

[observed] Development corrections: the preserved unused binary factoring
attempt needed guard/case normalization and bind association; its final
factored form replaces expensive repeated operand/operator splits in five
syntax inductions. Other corrections were stale `S4Homes.call` references,
a constructor case accidentally named `recipeCall`, the scoped tracing
context of buffer operands, ambiguous `Recipe` namespace opens, the
`toS3Item` namespace, and explicit configured-program dispatch reduction.
Intermediate elaboration errors reported temporary `sorryAx` dependencies;
no admission was written, and all final closures passed the audit.

[observed] `npm run check` sees tracked files only. The lane forbids staging,
so the orchestrator must add these files and rerun that gate. The new Lean
sources were independently built and audited, and separately checked for
source caps and whitespace.

## UTC milestones and remaining work

[observed] Resumed start: `2026-10-26T02:21:19Z`. One-hour checkpoint would be
`03:21:19Z`; hard deadline is `04:21:19Z`. Row closures: implicit return
`02:33:36Z`; explicit return `02:36:35Z`; loop exit `02:38:33Z`. Checked
assembly `02:38:37Z`; 605-closure audit `02:39:28Z`; default S4 build
`02:40:15Z`; default S3 build `02:43:27Z`. The lane completed before the
one-hour checkpoint; no one-hour reassessment or revised proof estimate was
needed.

[observed] All three assigned rows are closed. No open problem remains in
this lane. Full recipe refinement still depends on the other ten rows;
there is no new unconditional headline, receipt, deployment or timing claim.
Held-out inputs remain sealed. Integration of the field replacements belongs
to the orchestrator, as requested; the replacement constructor is already
kernel checked.

[observed] Peak sampled resident memory in the monitored foreground runs:
**3,009,298,432 bytes (3.009 GB, 2.803 GiB)**, below the
40 GB stop threshold. No memory interruption occurred. The initial manual
operand-helper development command preceded the libproc monitor; no peak
measurement is claimed for that command.

[observed] Final source/scope verification passed at `2026-10-26T02:44:27Z`.
End/handoff (`date -u`): **`2026-10-26T02:44:37Z`**. No staging or commit was made.
