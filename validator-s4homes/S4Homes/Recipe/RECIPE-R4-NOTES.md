# R4 atomic recipe rows — lane sc-s4qr4

[observed] Start (`date -u`): **2026-10-26 02:06:00 UTC**. Hard deadline:
04:06:00 UTC; one-hour checkpoint: 03:06:00 UTC. Sources for the assigned
statements are `../RECIPE-SPLIT.md`, `Assembly.lean`, and the matching
proved `../R4/IngressSyntax.lean` and `../R4/Terminal.lean`.

## Context pack

[observed] Foundation is empty. LLP 0000 and LLP 0002.003 are Draft/current.
Scope is the two atomicWide R4 boundary rows. Governing constraints:
LLP 0002.003#115-for-ccheever (bounded reusable proof ports and frozen S2
specification), #117-s3-the-generic-verified-lowering-proved (retain the S3
headline and deployment pins), #118-s4-the-route (reuse the defined-only
home relation and the checked lowering route), plus SEARCH.md and LOWERING.md.
The matching R3/R4 sources and Recipe/Transport.lean were read before editing.
No design change or LLP hand-off is needed.

## Closed rows and assembly

[observed] Import `S4Homes.Recipe.R4Rows`. All public names below have prefix
`Validator.Lower.FragmentV1.S4Homes.Recipe`:

```lean
ingress_syntax (p : Program) (candidate : AllocationCandidate) (image : Image)
    (compiled : (compiler atomicWide).compile_with p candidate = .ok image) :
    Nonempty (R4.EntrySyntax p candidate image)

terminal (p : Program) (candidate : AllocationCandidate) (image : Image)
    (compiled : (compiler atomicWide).compile_with p candidate = .ok image)
    (expressions : ExpressionCorrect atomicWide p image) :
    TerminalCorrect p image
```

[observed] These are exactly the two requested fields of `Rows atomicWide`.
There is no nozeroWide compiler equation, executing-machine premise, legacy
certificate or new home invariant among their hypotheses. The terminal row
keeps all of MachineCompletion's safety, observation and ABI conclusions.
Both public theorems use exactly `propext`, `Classical.choice`, `Quot.sound`.

### Interface requests

[inferred] No shared source/interface change is needed. In the orchestrator's
concrete integration module (downstream of Recipe.Assembly), import
`S4Homes.Recipe.R4Rows`, then construct the atomic rows with this exact term:

```lean
  Recipe.rows_of_r3 p candidate image compiled
    expressions callEntry explicitReturn implicitReturn returnResume
    data fallthrough loopExit jumps structural tests
```

[observed] This new proved constructor accepts the other eleven fields with
precisely their existing types and fills the two R4 fields internally:

```lean
  entrySyntax := Recipe.ingress_syntax p candidate image compiled
  terminal := Recipe.terminal p candidate image compiled
```

[observed] For the concrete lexer, use `lexerS3`, `lexerAllocation`,
`Recipe.lexerImage`, `Recipe.lexer_compiles` for the first four arguments.
The temporary integration check constructs `Rows atomicWide lexerS3
lexerAllocation Recipe.lexerImage` from a record containing only the other
eleven fields; it kernel-checks. R4Rows itself imports Assembly, so its new
constructor belongs in the downstream concrete row assembly.

## Transport and implementation choices

[observed] The port follows the existing nozeroWide R4 syntax proofs.
It reuses R4.Syntax's Growing/Modular/NodeFree/Internal predicates and primitive
laws, preparationCode and EntryHomes, label/subset/resolve/CodeSlice facts,
root identification, result-store safety/framing, return branch, observation,
and egress/ABI lemmas. Wide read syntax erases the recipe flags with
`Recipe.readHome_options` before applying the incumbent law. The existing
OperandSyntax/binaryAction boundary is imported; binary_factor extends the
syntax factorization to fallback operands and both option branches. The
four syntax inductions use it to avoid repeatedly expanding every operator.
The terminal semantic composition is the existing ReturnValues/TerminalReturn
proof, ported only to the new expression callback and ReturnPlan slices.
No operator, storage, observation or ABI semantics is re-proved.

[inferred] Choices beyond the brief: the isolated namespace `Recipe.R4Syntax`
and directory `Recipe/R4/`; bounded per-proof modules mirroring R4; factoring
binary RHS syntax after the naive port hit a heartbeat timeout; a small
`rows_of_r3` constructor so integration cannot require the already closed R4
fields; a temporary local kernel audit and foreground serial memory monitor.
These are lane implementation decisions, not human ratifications.

## Files

[observed] **24 new Lean files / 2280 lines**, maximum 190 lines:

- `R4/BinarySyntax.lean`
- `R4/Compiler.lean`
- `R4/Context.lean`
- `R4/Egress.lean`
- `R4/ExpressionBuilder.lean`
- `R4/ExpressionScope.lean`
- `R4/Function.lean`
- `R4/IngressSyntax.lean`
- `R4/Modular.lean`
- `R4/NodeFree.lean`
- `R4/Resolution.lean`
- `R4/ReturnCertificate.lean`
- `R4/ReturnPlan.lean`
- `R4/ReturnProgram.lean`
- `R4/ReturnRecipe.lean`
- `R4/ReturnSyntax.lean`
- `R4/ReturnTrace.lean`
- `R4/ReturnValues.lean`
- `R4/RootEgressSlice.lean`
- `R4/SliceExtraction.lean`
- `R4/StatementBuilder.lean`
- `R4/StatementRoot.lean`
- `R4/TerminalReturn.lean`
- `R4Rows.lean`

[observed] This note is the only additional new file. No tracked source was
modified; the incumbent, frozen IR, S3 sources/image/receipt, shared Recipe
contracts/assembly, lakefiles and compiler remain unchanged. No index write,
commit, stash, checkout/reset, remote command or subagent was used.

## Verification

[observed] Each command below runs from `validator-s4homes/`, with
`LEAN_NUM_THREADS=1`, foreground and serial. These are the exact successful
per-module command forms; dependency rechecks were repeated after editing
BinarySyntax/home-option transport. The final R4Rows rebuild includes the
public constructor. All **24 module targets pass**:

```sh
lake --log-level=error build S4Homes.Recipe.R4.BinarySyntax
lake --log-level=error build S4Homes.Recipe.R4.Compiler
lake --log-level=error build S4Homes.Recipe.R4.Context
lake --log-level=error build S4Homes.Recipe.R4.Egress
lake --log-level=error build S4Homes.Recipe.R4.ExpressionBuilder
lake --log-level=error build S4Homes.Recipe.R4.ExpressionScope
lake --log-level=error build S4Homes.Recipe.R4.Function
lake --log-level=error build S4Homes.Recipe.R4.IngressSyntax
lake --log-level=error build S4Homes.Recipe.R4.Modular
lake --log-level=error build S4Homes.Recipe.R4.NodeFree
lake --log-level=error build S4Homes.Recipe.R4.Resolution
lake --log-level=error build S4Homes.Recipe.R4.ReturnCertificate
lake --log-level=error build S4Homes.Recipe.R4.ReturnPlan
lake --log-level=error build S4Homes.Recipe.R4.ReturnProgram
lake --log-level=error build S4Homes.Recipe.R4.ReturnRecipe
lake --log-level=error build S4Homes.Recipe.R4.ReturnSyntax
lake --log-level=error build S4Homes.Recipe.R4.ReturnTrace
lake --log-level=error build S4Homes.Recipe.R4.ReturnValues
lake --log-level=error build S4Homes.Recipe.R4.RootEgressSlice
lake --log-level=error build S4Homes.Recipe.R4.SliceExtraction
lake --log-level=error build S4Homes.Recipe.R4.StatementBuilder
lake --log-level=error build S4Homes.Recipe.R4.StatementRoot
lake --log-level=error build S4Homes.Recipe.R4.TerminalReturn
lake --log-level=error build S4Homes.Recipe.R4Rows
```

[observed] The serial wrapper `/tmp/sc-s4qr4-build.py` invokes those commands,
records start/end and exit status in `/tmp/sc-s4qr4-build-records.log`, and
samples only its launched Lake process and children through libproc. The
initial `ps -o pid,ppid,rss,etime,command -ax` RSS probe was sandbox-denied.
The wrapper interrupts an owned process above 40,000,000,000 resident bytes;
no interruption was needed. Early development failures were ordinary proof/
namespace errors: the unfactored binary induction first left its binary goal,
then exceeded 1,000,000 heartbeats; binary_factor needed the atomic-option
case split; a missing imported lift_error; an accidentally renamed source
constructor; and inherited Static/ContextAt namespace collisions. They were
corrected and all affected targets rebuilt. Two early build invocations from
the repo root failed before running Lean because no lakefile exists there.
The child-RSS monitor's count handling was corrected before the successful
BinarySyntax and all subsequent monitored builds.

| Command | Result |
| --- | --- |
| `lake build S4Homes.Recipe.R4.ExpressionBuilder` (initial unsilenced invocation), then the per-module commands above | Initial errors corrected; final targets all pass |
| `lake --log-level=error build S4Homes.Recipe.Headline` | Pass; existing conditional headline still compiles |
| `lake env lean /tmp/sc-s4qr4-audit.lean` | Pass: 418 new declarations / 284 theorem closures, zero admissions, added axioms or overrides; concrete row assembly without either R4 hypothesis typechecks; both public rows and constructor closure use exactly the standard three axioms |
| Default `lake build` in validator-s4homes | Pass, 4,622 jobs; S4 gate has exact zero admissions and eight literal pins |
| `lake env lean S4Homes/Axioms.lean` | Pass: exact zero admissions; 27,564 reachable declarations / no project overrides; 78 owned declarations without admissions or added axioms; 2,142 source files checked |
| `python3 -I showcase/lexer/arm-d/check_literal.py` (repo root) | Pass: unchanged 17,785 words / 71,140 bytes; SHA-256 af972a8a11b41b749a3e1d48ffbc914c55ba2e3758b9de1dc07544c9f3bee9f9 |
| `git diff --check`; `git diff --exit-code -- validator showcase/lexer/fragment/ir validator-s4homes/S4Homes/R4 validator-s4homes/S4Homes/Recipe/Assembly.lean` | Pass; protected tracked trees unchanged |
| Python assertions over all 24 new sources | Pass: 1,500-line cap, final newline, trailing whitespace, no prohibited proof tokens |

[observed] Remaining final-check results and UTC end follow below. `npm run
check` sees tracked files only; lane rules prohibit staging, so the orchestrator
must add the new files and rerun it. The new Lean files are checked directly.
No benchmark or held-out input was read or run.

## UTC milestones and remaining work

[observed] All dates below are 2026-10-26, UTC, from the serial build records
or `date -u`:

| Milestone | UTC |
| --- | --- |
| Start | 02:06:00 |
| Binary syntax / builder framing first closed | 02:13:03 |
| R4 ingress syntax first closed | 02:14:16 |
| R4 terminal row first closed | 02:18:33 |
| All ports rebuilt with explicit option erasure | 02:21:02 |
| S4 default build and direct audit pass | 02:23:12 |
| Public constructor and concrete row/axiom audit pass | 02:23:47 |

[observed] Both assigned rows are closed; **no open goals or named hypotheses
remain for this lane**, beyond the precise pre-existing ExpressionCorrect
premise on terminal. The recipe headline remains conditional on the other
eleven rows, owned by the other lanes. No unconditional atomic refinement,
new deployment receipt or timing result is claimed. The one-hour checkpoint
and two-hour deadline were not reached; no revised proof estimate is needed.

## Final checks

[observed] `lake build` in `validator/` passes (4,394 jobs, completed
02:27:25 UTC). Its S3 gate reports exact zero admissions, 26,632 reachable
declarations with no project overrides, 127 owned declarations without direct
admissions or added axioms, and 1,501 checked Lean sources. Direct
`lake env lean Validator/S3/Axioms.lean` also passes, completed 02:27:59 UTC,
with those same counts. S3's headline and pins remain intact.

[observed] `npm run check` at the repo root passes: 22/22 caps regressions,
issue formatting, 127 LLP documents / 2,773 refs / 4,660 tracked files,
zero errors / unchecked; 5.28 seconds. `git diff --exit-code` also passes:
all tracked files are unchanged. New-file whitespace/newline/cap assertions
pass for all 25 files (24 Lean sources plus this note).

[observed] The largest sampled owned-process RSS across the monitored runs
is 3,007,692,800 bytes (2.801 GiB), during the final S3 default build.
The first exploratory unmonitored commands have no claimed peak-RSS figure.
All successful new-module checks and final gates used the foreground serial
monitor. No process approached the 40 GB stop threshold.

[observed] Final refreshed `lake env lean S4Homes/Axioms.lean` passes at
02:29:36 UTC, after adding the public constructor: the exact admission set
is empty, all eight literal pins pass, the 27,564-declaration closure has no
project overrides, and all 2,142 Lean sources pass the source audit.

[observed] **End/handoff (`date -u`): 2026-10-26 02:30:13 UTC.** Both assigned rows
are closed and all final checks pass. The one-hour checkpoint was not reached.
The orchestrator still needs to add the 25 new files, use the exact constructor
above in its combined concrete assembly, and rerun the tracked-file gate.
