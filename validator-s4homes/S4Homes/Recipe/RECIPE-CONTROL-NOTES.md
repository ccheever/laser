# Recipe R3 control rows: lane sc-s4qctl

[observed] Start (`date -u`): **2026-10-26T01:59:35Z**. Assigned scope:
R3 fallthrough, jumps, structural control and tests from `../RECIPE-SPLIT.md`.
The covering nozeroWide proofs are `../R3/{Fallthrough,Jumps,Structural,Tests}.lean`.
Governing context: LLP 0002.003 §11.5, §11.7 and §11.8; SEARCH.md and LOWERING.md.
Foundation is empty; the governing RFC remains Draft/current. No hand-off to
another skill is needed.

## Closed rows

[observed] All names below have prefix
`Validator.Lower.FragmentV1.S4Homes.Recipe`. Each takes
`(p : Program) (candidate : AllocationCandidate) (image : Image)`
`(h : Static atomicWide p candidate image) (homes : HomeLaws)`.

| Module / theorem | Exact conclusion | First successful build UTC |
|---|---|---|
| `Fallthrough.lean:fallthrough` | `R3.FallthroughSteps p image` | 02:15:12 |
| `Jumps.lean:jump_steps` | `R3.JumpSteps p image` | 02:16:35 |
| `Structural.lean:structural_steps` | `R3.StructuralSteps p image` | 02:16:38 |
| `Tests.lean:test_steps` | `ExpressionCorrect atomicWide p image → R3.TestSteps p image` | 02:19:00 |

[observed] Tests retain precisely the expression premise requested by the
recipe split. The four row theorems have no added semantic or execution
hypothesis. A fresh Lean probe checks their full types as one conjunction.
Each theorem's axiom set is exactly `propext`, `Classical.choice`, `Quot.sound`.
The complete new-module audit checks **54 modules, 481 declarations and 382
theorem closures**, with zero admissions or extra axioms.

[observed] Syntax extraction now follows `recipeProgram`, `recipeFunction`,
`recipeStatement` and `recipeExpression`, with `Static atomicWide` and the
recipe expression slice. The `Control/` and `TestSupport/` modules transport
the corresponding proved R3 modules. Source inversion, the representation,
PC-only paths, stream containers, resolver laws, generic builder primitives,
function-prefix metadata, jump selectors and jump-case assembly are reused.
No legacy compilation certificate is assumed for the recipe image.

[observed] `Control/BinarySyntax.lean` factors the actual binary emitter into
its operand match and the existing `R3.ExpressionProof.binaryAction`, and
proves their exact builder equality. It imports the closed operand syntax.
The new tail, metadata and branch/pool-reference proofs handle this syntax
without proving operand semantics again. The existing recipe expression row
supplies those semantics to tests. `Recipe/Transport.lean` remains unchanged.

## Interface requests

[inferred] No compiler, relation, allocator, frozen IR, lakefile or shared
proof-interface edit is needed. The orchestrator owns assembly wiring. Import:

```lean
import S4Homes.Recipe.Fallthrough
import S4Homes.Recipe.Jumps
import S4Homes.Recipe.Structural
import S4Homes.Recipe.Tests
```

[inferred] When constructing `Rows atomicWide p candidate image`, discharge
these exact four fields (the partial application in `tests` is intentional):

```lean
let h := Recipe.static_of_compile atomicWide p candidate image compiled
-- The remaining Rows fields are supplied by their owning lanes.
fallthrough := Recipe.fallthrough p candidate image h homes
jumps := Recipe.jump_steps p candidate image h homes
structural := Recipe.structural_steps p candidate image h homes
tests := Recipe.test_steps p candidate image h homes
```

[observed] `compiled` has type
`(compiler atomicWide).compile_with p candidate = .ok image`; `homes` has type
`HomeLaws`. The concrete lexer uses `Recipe.lexer_compiles` and `home_laws`.
These terms were checked against the existing predicates used in `Rows`.
The shared `Assembly.lean`, `Headline.lean` and recipe split table are untouched.
The orchestrator can mark all four assigned table rows closed and reference
these modules. The unconditional atomicWide headline still requires the
other lanes' rows.

## Files

[observed] Only new files under `S4Homes/Recipe/`: the four row modules above,
this note, and the following 50 helper modules. No tracked file changed.
All **54 Lean modules / 5,480 lines** are below the 1,500-line source cap;
maximum is 338 lines.

[observed] `Control/`: `BinarySyntax`, `Conditional`, `Context`, `Entries`, `EntryShapes`, `Extraction`, `FunctionBody`, `FunctionNodes`, `FunctionTraversal`, `GlobalNodes`, `JumpExecution`, `JumpShape`, `LoopConditionShape`, `LoopTraversal`, `Metadata`, `NodeCode`, `Paths`, `PreparationSupport`, `Shape`, `Stream`, `Substatements`, `Tail`, `Traversal`, `Unique`.

[observed] `TestSupport/`: `Branch`, `BranchArmsShape`, `BranchExpressionShape`, `BranchShape`, `Build`, `Certificate`, `Context`, `DataMetadata`, `EntryShapes`, `ExpressionTrace`, `Extraction`, `FunctionNodes`, `GlobalNodes`, `LoopBody`, `LoopBodyShape`, `LoopHeadShape`, `LoopNextShape`, `LoopTestExpressionShape`, `Metadata`, `NodeKeys`, `NodeUniqueness`, `Slices`, `StatementBuild`, `StatementExtraction`, `StatementShape`, `Substatements`.

## Verification and milestones

[observed] All Lake/Lean work ran in the foreground with `LEAN_NUM_THREADS=1`,
using warm artifacts and serial module builds. The final serial pass checked
55 targets: all 54 new modules plus the existing operand-syntax dependency.
Commands below are from the repository root unless a directory is specified.
[observed] Across recorded module-development and final invocations: 219 calls,
205 successful calls and 14 failures subsequently corrected; the final 55-target
pass is wholly successful. The raw serial driver expands the target list into one
`lake --log-level=error build MODULE` call per module, in dependency order.

| Command | Final result |
|---|---|
| `python3 /tmp/sc-s4qctl-build.py S4Homes.Recipe.Fallthrough S4Homes.Recipe.Jumps S4Homes.Recipe.Structural S4Homes.Recipe.Tests` | Pass, 55/55 targets, final pass completed 02:20:02 UTC |
| `lake env lean /tmp/sc-s4qctl-audit.lean` in `validator-s4homes/` | Pass; exact four row types; 54 modules / 481 declarations / 382 theorem closures; zero admissions or extra axioms, complete by `date -u` 02:22:05 UTC |
| `lake build` in `validator-s4homes/` | Pass, 4,622 jobs; S4Homes.Axioms: 0 admissions, eight canonical literal pins, 27,564 reachable declarations without overrides, 2,172 sources checked |
| `lake build` in `validator/` | Pass, 4,394 jobs; S3 audit: 0 admissions, 26,632 reachable declarations without overrides, 127 owned declarations, 1,501 sources checked |
| `python3 -I showcase/lexer/arm-d/check_literal.py` | Pass, 17,785 words / 71,140 bytes, unchanged SHA-256 `af972a8a11b41b749a3e1d48ffbc914c55ba2e3758b9de1dc07544c9f3bee9f9` |
| `npm run check` | Pass, 22/22 cap regressions; issue formatting; 127 LLP docs / 2,803 refs / 4,690 tracked files; zero errors / unchecked, 6.39 s |
| `git diff --check`; `git diff --exit-code -- validator showcase/lexer/fragment/ir` | Pass; frozen IR and S3 sources unchanged |
| Python per-source line-cap and whitespace assertions | Pass, 54 modules; maximum 338 lines; zero trailing whitespace |

[observed] Exact per-module commands, exit codes, owned PIDs, UTC starts and
sampled resident memory are retained in ignored
`showcase/lexer/arm-d/experiments/raw/sc-s4qctl-build-records.jsonl`.
The audit, serial driver and final-check driver are copied beside it, along
with per-module logs and `sc-s4qctl-check-records.jsonl`.

[observed] Development invocations also used the serial driver with targets
`S4Homes.Recipe.Control.Tail`, `S4Homes.Recipe.Control.BinarySyntax`,
`S4Homes.Recipe.Tests`, and the three-row suffix
`S4Homes.Recipe.Jumps S4Homes.Recipe.Structural S4Homes.Recipe.Tests`.
Before the final pass, ordinary failures exposed binary matching/bind
association, a literal-pattern split, missing recipe imports, namespace
ambiguities/reopened namespaces, and configuredProgram reduction. All were
corrected; no failure was replaced by an admitted goal. Three early tail
searches were interrupted while restructuring. The temporary audit needed
namespace qualification for the source Program and Lean.Name; its final
execution passes.

[observed] `ps -o pid,ppid,rss,comm -ax` is denied by the sandbox. The serial
and final-check drivers instead sample their own descendants through macOS
libproc and interrupt above 40 GB. Peak recorded resident memory: **2.810 GiB** (S3 default build).
No memory-threshold interruption, detached Lean, clean/cache removal, remote
command, subagent, staging, commit, stash, checkout/reset or push was used.

[observed] `npm run check` inspects tracked files only. Lane rules forbid
staging; the orchestrator must add these files and rerun it. New sources were
independently kernel-checked and checked for the source cap and whitespace.

## Decisions and remaining work

[inferred] Choices beyond the brief: preserve the two established helper
boundaries (`Control` and `TestSupport`) for predictable syntax transport;
reuse option-independent streams and PC paths; factor binary syntax to keep
operand matching independent of operator matching; retain the old jump
selectors and generic case assembly; use a temporary libproc-monitored serial
driver after sandboxed ps failed. These are lane choices, not human ratifications.

[observed] No assigned row remains open. The existing expression premise of
tests is preserved. Assembly integration is the orchestrator's reserved task;
other recipe rows, whole-image acceptance, timing and held-out validation are
outside this lane. Held-out inputs were not accessed. No new performance
claim, receipt or unconditional atomicWide refinement is made.

[observed] The one-hour checkpoint at 02:59:35 UTC and hard deadline at
03:59:35 UTC were not reached. All four rows first built by 02:19:00 UTC;
the final serial pass completed at 02:20:02 UTC; fresh exact-type/closure audit
passed by 02:22:05 UTC. End (`date -u`): **2026-10-26T02:27:55Z**.
Assigned remaining proof estimate: zero; the one-hour checkpoint was not reached.
