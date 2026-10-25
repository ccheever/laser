# R4 terminal_syntax — sc-s4hr4b

[observed] Start: `2026-10-25T22:16:24Z`; plan: `2026-10-25T22:17:36Z`.

[inferred] Scope: prove the existing `R4.terminal_syntax` statement by
transporting S3's return-node tracking, isolated expression slices, and root
egress extraction through R4's actual compiler/resolver witnesses. No source
IR, S3 source, allocation, compiler options, expression semantics, or
`terminal_expressions` changes are in scope.

[observed] `S4Homes/R4/REPORT.md` was absent from the initial checkout; reading
it failed with “No such file or directory”. The exact target was read from
`Terminal.lean`, along with all the existing R4 syntax interfaces. The full
S4HOMES-SPLIT report and governing LLP sections were read.

[inferred] Governing context: LLP 0002.003 §11.5, §11.7, §11.8 (Draft/current),
`showcase/SEARCH.md`, `showcase/LOWERING.md`. Foundation is empty. This change
keeps the frozen specification, S3 receipt and sources, default image, and
runtime relation intact. No new process apparatus is installed.

## Proof and reuse

[observed] `Syntax.return_plan` has exactly the expanded target statement.
It constructs a `Certificate.Context` and `R4.ReturnPlan` for every related
root return node in successful actual `compiler nozeroWide` output. Its
axioms are `propext`, `Classical.choice`, `Quot.sound` only, as printed by
`lake build S4Homes.R4.SyntaxReturnPlan` (1,153 jobs).

[observed] S3's certificate and the actual allocator have distinct nominal
item/node/accumulator types. The new syntax modules adapt S3's proved
Boundary.Modular, NodeFree, ExpressionScope, ReturnTrace, ReturnProgram,
ReturnRecipe, LabelSubset, RecipeSlice, SliceExtraction, InstructionSlice,
EgressSyntax, RootEgressSlice, ReturnCertificate, and ReturnPlan arguments
to the actual allocator types and S4 context. Generic list/map/lookup facts,
the physical compact recipes, and R4's existing actual compiled_resolution,
root_parts, lowerFunction_entry_factor, growing_statement, saved-link root
identification, and metadata projection are reused. No execution theorem or
successful whole-run premise is added.

[observed] Closed dependencies: return origin tracking through all statement
forms, calls and complete functions/programs; isolated expression builder
runs; local/global label resolution and exact slices; result stores; branch
to the actual root return label; exact root egress; matching node/start PC.

[observed] Exact-statement closure milestone: `2026-10-25T22:25:28Z`
(recorded by `date -u` after the audit).
`lake env lean /private/tmp/sc-s4hr4b-Audit.lean` accepted
`Syntax.return_plan p candidate image compiled : TerminalSyntaxCorrect p image`
and enforced the standard-three axiom whitelist. The proof was wired into the existing declaration at `2026-10-25T22:27:18Z`;
its final module build/audit follows below.

## Verification

[observed] Commands were run in the foreground, with no detached sessions,
remote command, subagent, git index mutation, commit, clean, or cache deletion.
`ps` and `/usr/bin/time -l` process accounting are blocked by the sandbox.
The largest observed individual new-module elaboration was 8.0 seconds;
process RSS could not be sampled through the blocked process interfaces.

[observed] Successful targeted builds so far:

- `LEAN_NUM_THREADS=1 lake build S4Homes.R4.SyntaxReturnProgram`: pass, 1,036 jobs.
- `LEAN_NUM_THREADS=1 lake build S4Homes.R4.SyntaxEgress`: pass.
- `LEAN_NUM_THREADS=1 lake build S4Homes.R4.SyntaxInstructionSlice`: pass, 1,142 jobs.
- `LEAN_NUM_THREADS=1 lake build S4Homes.R4.SyntaxReturnCertificate`: pass, 1,144 jobs.
- `LEAN_NUM_THREADS=1 lake build S4Homes.R4.SyntaxRootEgressSlice`: pass, 1,149 jobs.
- `LEAN_NUM_THREADS=1 lake build S4Homes.R4.SyntaxReturnPlan`: pass, 1,153 jobs;
  final proof uses only the standard three axioms.

[observed] Iteration failures: two initial Lake calls accidentally used the
repository root and failed because it has no Lake configuration. An attempted
direct reuse of S3's generic builder predicates failed because its certificate
state is a distinct type. The actual-builder adaptations then exposed routine
arity, import/namespace, and metadata projection errors; those are fixed in
the successful builds above. Early multi-target builds allowed Lake to build
independent small modules concurrently; later builds use one target at a time
and `LEAN_NUM_THREADS=1`. No process was detached or left running.

## Integration and decisions

[observed] `Attempt.lean` already contains the R4 wiring:

```lean
  exact R4.boundary_correct p candidate image compiled homes
```

[inferred] No `Attempt.lean` change is needed for this sub-row. The integration
adds the required direct import of `S4Homes.R4.SyntaxReturnPlan` in `Terminal.lean`, then
replace only the `terminal_syntax` body with:

```lean
  exact Syntax.return_plan p candidate image compiled
```

[inferred] Decision beyond the brief's exact wording: the necessary import is
part of wiring the requested proof replacement. An early optional import
clarification was unnecessary; integration proceeds under the original task
authorization, without treating elapsed time as approval. `Terminal.lean`
changes only that import and the requested proof body. `terminal_expressions`
and all shared files are unchanged.

[inferred] Other implementation choices: split the transported syntax proof
at S3's existing module boundaries; retain actual allocator item/state types
instead of changing either compiler or introducing a new shared interface;
use `Syntax.metadata` to construct the required certificate context. No shared
definition changes or interface requests remain.


## Files

[observed] New proof modules, all under `validator-s4homes/S4Homes/R4/`:

- `SyntaxEgress.lean`
- `SyntaxExpressionScope.lean`
- `SyntaxInstructionSlice.lean`
- `SyntaxLabelSubset.lean`
- `SyntaxModular.lean`
- `SyntaxNodeFree.lean`
- `SyntaxRecipeSlice.lean`
- `SyntaxReturnCertificate.lean`
- `SyntaxReturnPlan.lean`
- `SyntaxReturnProgram.lean`
- `SyntaxReturnRecipe.lean`
- `SyntaxReturnTrace.lean`
- `SyntaxRootEgressSlice.lean`
- `SyntaxSliceExtraction.lean`

[observed] Also created this report. Modified only `R4/Terminal.lean` among
existing files: one required import plus the requested one-line proof body.
All new source files are below the 1,500-line cap. No index operations or
commits were performed; the orchestrator must stage the new files and rerun
`npm run check`, which only sees tracked files.

## Final checks

[observed] `npm run check`: pass, 22/22 cap regressions, issue format pass,
127 LLP docs / 2,190 refs / 4,115 tracked files, zero errors (4.35 seconds).
`git diff --check` and manual cap/whitespace/final-newline checks on all 15
new files: pass. Python compared the complete `terminal_expressions` source
row against HEAD: exact equality.

[observed] `python3 -I showcase/lexer/arm-d/check_literal.py`: pass, unchanged
17,785 words / 71,140 bytes, image SHA-256
`af972a8a11b41b749a3e1d48ffbc914c55ba2e3758b9de1dc07544c9f3bee9f9`.


[observed] **`terminal_syntax` closed: `2026-10-25T22:30:14Z`** (`date -u`
after the integrated declaration audit). `LEAN_NUM_THREADS=1 lake build
S4Homes.R4.Terminal`: pass, 1,187 jobs. `lake env lean
/private/tmp/sc-s4hr4b-IntegratedAudit.lean`: pass; it typechecked the actual
`terminal_syntax` against `TerminalSyntaxCorrect` and enforced an axiom
whitelist, producing exactly `[propext, Classical.choice, Quot.sound]`.
The unchanged `terminal_expressions` admission is still reported honestly;
R4 as a whole and the S4 headline are not claimed admission-free.

[observed] From `validator/`, `LEAN_NUM_THREADS=1 lake build`: pass,
4,394 jobs. S3's admission audit reports zero admissions, 26,632 reachable
declarations, no project overrides, 127 owned declarations with no direct
admissions/added axioms, and 1,501 checked Lean sources. The S3 closure and
literal receipt remain intact.

[observed] Failed exploratory verification commands (all resolved or abandoned):
`lake build S4Homes.R4.SyntaxNodeFree S4Homes.R4.SyntaxExpressionScope`
first failed at the wrong working directory, then at the distinct certificate
accumulator types; the actual-builder adaptations passed via later targeted
builds. The multi-target tracking build
`lake build S4Homes.R4.SyntaxNodeFree S4Homes.R4.SyntaxExpressionScope
S4Homes.R4.SyntaxReturnProgram S4Homes.R4.SyntaxLabelSubset` exposed a helper
arity error, fixed in the successful serial program build. `lake env lean
/private/tmp/sc-s4hr4b-Repr.lean` rejected the attempted identity of the two
nominal item/accumulator representations; no such identity is assumed by the
proof. Intermediate serial builds of ReturnProgram, SyntaxEgress,
SyntaxReturnCertificate, and SyntaxReturnPlan exposed helper-arity,
namespace/import, metadata-projection and local-let rewrite errors; their
final successful results are listed above. `ps -o ...` and
`/usr/bin/time -l ...` could not report process accounting because the sandbox
denied those interfaces. These failures are not verification claims.


[observed] From `validator-s4homes/`, final `LEAN_NUM_THREADS=1 lake build`:
pass, 3,476 jobs. The S4 headline continues to report its inherited admissions
(`lexer_compiles`, `step_simulates`, and `terminal_expressions`); this lane
removes only `terminal_syntax` and adds no admissions.

[observed] Final `npm run check`: pass, 22/22 cap regressions, issue format
pass, 127 LLP documents / 2,190 refs / 4,115 tracked files, zero errors.
Final `git diff --check` and explicit new-file cap/whitespace checks:
pass, 15 new files, zero errors. All commands have completed; no process was
left running by this lane.

[observed] Done against this brief: the exact requested declaration is proved,
its successful actual compiler-output witness is preserved, the three wide
expression slices and resolved root egress are constructed, and the
unchanged S3 gate and literal checker pass. `terminal_expressions` is untouched.
No open syntax goals, shared-interface requests, commits, or index mutations.
The one-hour/two-hour checkpoints were not reached because this sub-row closed
and verification finished before one hour.

[observed] End: `2026-10-25T22:31:08Z` (`date -u`).
