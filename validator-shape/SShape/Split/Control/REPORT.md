# Shape control row report

**Author:** Codex, lane sc-shape-control

**Date:** 2026-10-29 UTC

## Result

[observed] `SShape.Split.Control.proof : SShape.Split.ControlRow` is closed in
`Proof.lean`. It proves actual `Word.Located` for the frozen shaped projection
and the final external return PC for every `SShape.Run`.
`raw/control/final-axioms-02.log` reports exactly `propext`,
`Classical.choice`, and `Quot.sound`.

[observed] No existing tracked file was changed. The 78 new Lean modules and
this report are all under `validator-shape/SShape/Split/Control/`. Logs and
intermediate build evidence are under the ignored `validator-shape/raw/control/`.
No commit, staging operation, checkout, reset, stash, remote command, or
subagent was used. No other `SShape.Split.<Row>` directory is imported.

## Proof and implementation choices

[inferred] The local boundary invariant relates live GP values and flags,
common readable data bytes, and paired code origins in x30 and initialized
saved-link words. Its interprocedural live-demand proposal is quoted, then
kernel-checked at all 4,419 source sites in 70 bounded chunks. Calls use the
actual callee edge; returns use the actual paired continuation origin. There
are 21 source call sites. The prior tuned control proof supplies actual
source-prefix provenance for ordinary reads and saved-link exclusions.

[inferred] Complete pure CFGs are replay boundaries. Small instruction
literals are pinned to the actual frozen source and target images. The four
source paths and arithmetic replacements are proved on arbitrary 64-bit
operands. This avoids needing a byte-origin assumption: monotonicity excludes
folded-letter inputs above 122, and a finite 123-case kernel check proves the
remaining folding identity. Register x17, flags, and macro 3's x5 are framed
according to checked exit liveness. This stronger arithmetic route, the new
local live-demand relation, and the deferred source suffix were lane choices.

[inferred] `Deferred` consumes the actual source trace one instruction at a
time while a whole CFG's remaining source instructions emit nothing. The
three newline pieces preserve both guards and emit exactly 2, 4, and 2 target
words at source indices 76, 80, and 88. The local execution coordinate map
uses 76→76, 80→78, 88→82, and 91→84; the checked physical map remains unchanged.
Source-prefix history justifies both actual newline loads before their equal
values select an edge. No safety, memory, or values row is a premise.

[inferred] `Axioms.lean` and the local `Audit.lean` are task-specific validation
entry points. The latter checks every imported control-owned declaration and
the closed theorem's full dependency closure; it adds no repository gate.
The final proof uses `bv_omega` and finite `decide +kernel`, with no SAT tactic.

## Verification

[observed] Every Lean/Lake invocation, including unsuccessful development
attempts, ran through `/Users/ccheever/projects/laser-lanes/_orch/lean-guard.py`
with logs in `raw/control/`. Commands ran one guard at a time with
`LAKE_JOBS=1` and `LEAN_NUM_THREADS=1`; physical memory stayed below 32 GB.
The table gives the final verification commands; their complete output is in
the named logs. Paths below are relative to `validator-shape` except the two
repository commands.

| Command | Result | Log |
|---|---|---|
| `lake build SShape.Split.Control.Proof` | Pass; 8,638 build jobs, 0 errors | `final-proof-build.log` |
| `lake build` | Pass; 8,572 build jobs, 0 errors | `final-build-02.log` |
| `lake env lean -M 30000 SShape/Split/Control/Axioms.lean` | Pass; exactly 3 standard axioms | `final-axioms-02.log` |
| `lake env lean -M 30000 SShape/Split/Control/Audit.lean` | Pass; 1,908 owned declarations, 1,592 theorems, 78 sources, 66,418 reachable declarations; 0 admissions, no added axioms or execution overrides | `final-control-audit.log` |
| `lake env lean -M 30000 SShape/Audit.lean` | Pass; 1,194 owned declarations, 947 theorems, 104 sources, 69,852 reachable declarations; 0 admissions, no added axioms or execution overrides | `final-package-audit.log` |
| `npm run check` (repository root) | Pass; 7 budget categories, 22/22 caps tests, issue format passed; 130 LLP documents, 7,699 references, 11,622 files, 0 errors or unchecked references | `final-npm.log` |
| `git diff --check` (repository root) | Pass; exit 0, no whitespace errors | `final-diff-check.log` |
| Per-file `git diff --no-index --check /dev/null <file>` for all lane files, plus the 1,500-line cap | Pass; 79/79 files, 78 Lean sources within cap | `final-new-files-02.log` |

[observed] The repository gate inspects tracked files. These additions remain
unstaged as required; the orchestrator must rerun the gate after adding them.
The independent package source audit inspected all 104 current Lean sources,
including these 78 additions. The largest new source file has 161 lines;
the Lean additions total 4,426 lines.

[observed] The frozen SHA-256 pins remained:

- `Rows.lean`: `e38833587d194706980299719fb4660667b017a0d4187e7f14b04bde6e7fdb51`.
- `Assembly.lean`: `c49176f1bcc61ec07b2eb4a3ae0d4b801d0d68c5c9ce47281d5084e7e55cc33a`.
- `Run.lean`: `bc10f9e66563ffc5281d1711cdaddbdac40083ae5c72d8f2c64381b461ca24e5`.
- `Endpoint.lean`: `c5c42757d766658f97c1f30622871b2989094078760f4ca237f6fccf669cf61a`.

## Time, memory, and failed approaches

[observed] UTC checkpoints were recorded with `date -u` in the tool transcript
and `raw/control/milestones.txt`. Durations below are between recorded
checkpoints; builds and source preparation sometimes overlapped.

| Checkpoint | UTC | Since previous |
|---|---|---|
| Start | 2026-10-29 20:10:51 | — |
| Actual tuned-prefix provenance and all demand checks | 20:39:36 | 28m 45s |
| Pure source/target calculations and literal pins | 21:17:37 | 38m 01s |
| Actual whole-CFG replay and coordinate adapters compiled | 21:55:52 | 38m 15s |
| Ordinary cases and newline guard/increment assembled | 22:03:07 | 7m 15s |
| Initial headline build; axiom check still required | 22:05:12 | 2m 05s |
| Standard-axiom headline verified | 22:13:52 | 8m 40s |
| Closed-row audit passed | 22:14:20 | 28s |
| Frozen package audit passed | 22:15:14 | 54s |
| Repository gate passed | 22:15:37 | 23s |
| End | 2026-10-29 22:17:55 UTC | Total 2h 07m 04s |

[observed] The largest measured process was **31.46 GB** in the unsuccessful
`Arithmetic.lean` whole SAT-certificate kernel reduction
(`KernelArithmetic-02.log`, 86.7 s). Lean rejected that attempt for excessive
memory; the guard's 32 GB limit was never raised. An earlier direct ISA
expansion in `Pure0.lean` peaked at 23.48 GB and failed with deep recursion.
The successful replacement source/target arithmetic build peaked at
**5.43 GB** (`KernelPure-02.log`, 97.7 s); the closed-row audit peaked at
4.21 GB (33.3 s). The final headline axiom check peaked at 2.92 GB (1.4 s).

[observed] The initial headline used default `bv_decide`. The required axiom
print exposed its generated native-checking axioms (`final-axioms.log`), so
that build was rejected. A local SAT-certificate kernel evaluator then hit
the memory limit above and was removed. The final approach uses finite
bounded folding checks and arithmetic proofs throughout, and both complete
audits passed. Development errors and their corrected builds remain in
`raw/control/*.log`; the failed experimental `Probe.lean` and `KernelBV.lean`
were removed from the delivered sources.

[observed] An early interrupted liveness proposal left recorded build PIDs
running briefly. They exited on their own before further guarded work; no
process outside the recorded build tree was killed. The final liveness
proposal converged in four passes and its result was independently checked.

## Completion and remaining work

[observed] The assigned `ControlRow` theorem, exact axiom check, actual package
audit, row dependency audit, repository gate, and required report are complete
with the passing final receipts above. The other three rows and the unconditional
four-row assembly belong to the orchestrator's program and are outside this
lane. No shared statement repair or open proof problem remains.

[inferred] Remaining lane estimate: **0 hours**.
Integration requires importing `SShape.Split.Control.Proof`, staging this
directory, and rerunning the repository gate; the orchestrator owns those
operations and the commit.

## Files created

[observed] All paths below are relative to
`validator-shape/SShape/Split/Control/`; no existing tracked file was edited.

```text
Address.lean
Arithmetic.lean
Audit.lean
Axioms.lean
Checks.lean
Checks/G00.lean
Checks/G01.lean
Checks/G02.lean
Checks/G03.lean
Checks/G04.lean
Checks/G05.lean
Checks/G06.lean
Checks/G07.lean
Checks/G08.lean
Checks/G09.lean
ConditionalFacts.lean
Coordinate.lean
CoordinateFacts.lean
CoordinateMap.lean
Data.lean
DataDefs.lean
Deferred.lean
Demand.lean
EffectInputs.lean
Follow.lean
HeapSteps.lean
History.lean
Invariant.lean
LocalPath.lean
Locations.lean
MacroCode.lean
MacroFacts.lean
MacroFrame.lean
MacroPaths.lean
MacroReplay.lean
Memory.lean
MemoryData.lean
MemoryFacts.lean
MemoryOps.lean
NewlineByte.lean
NewlineByteCalc.lean
NewlineCode.lean
NewlineFacts.lean
NewlineGuard.lean
NewlineGuardCalc.lean
NewlineInc.lean
NewlineIncCalc.lean
NewlineRead.lean
Offsets.lean
Ordinary.lean
OrdinaryFacts.lean
PCOnly.lean
Progress.lean
Proof.lean
Pure0.lean
Pure1.lean
Pure2.lean
Pure3.lean
PureReplay.lean
ReadDomain.lean
RowADR.lean
RowBranch.lean
RowConditional.lean
RowLoad.lean
RowReturn.lean
RowScalar.lean
RowStore.lean
Saved.lean
Scalar.lean
ScalarFacts.lean
Segments.lean
Sequential.lean
SmallSteps.lean
Source.lean
Static.lean
StoreHeap.lean
Targets.lean
Witness.lean
REPORT.md
```
