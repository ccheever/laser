# V2 root_values lane

[observed] Start: `2026-10-26T01:30:51Z` (`date -u`). The worktree began
clean at the supplied branch. Only the two Lean modules and this note are new;
no shared source, frozen IR, canonical predicate, image, or build configuration
was edited. No staging, commit, remote operation, subagent, or held-out input.

## Result

[observed] `RootValues.lean` proves:

```lean
root_values_of_memory : RootMemoryAgrees → RootValuesAgree

root_values :
  (EmitRefines → ScanRefines → RootMemoryAgrees) →
  EmitRefines → ScanRefines → RootValuesAgree

root_function_assembly_of_progress_memory :
  RootCompletes → RootMemoryAgrees → RootRefines
```

[observed] The existing `RootMemoryAgrees` in `V2/RootSplit.lean` already
contains equality of the two checked observations and both complete root
effects, quantified over the same actual `RootRuns`. `Observation` retains all
three returned counts (`FragmentV1Relation.lean`, `Observation`/`observeResult`).
Successful observation accepts only three w64 values. Reconstructing them with
`BitVec.ofNat` proves exact list equality, including refusal cases. Both effects
preserve all formal reads because the root's mutable-formal list is empty.
`S4Shape.caller_cells_equal` then supplies owned-cell equality using the existing
entry map and separation assumptions. No execution witnesses are replaced.

[observed] This removes an independent `root_values` obligation from assembly.
It does **not** prove `RootValuesAgree` from EmitRefines/ScanRefines alone, or
close the existing root-memory or root-progress rows. There are no new residual
rows, tail certificates, stage assumptions, or admissions in the final code.

## Interface requests

[inferred] Orchestrator: import `S4Shape.V2.RootValues` in `V2/Attempt.lean`.
The minimal integration when constructing `SemanticRows` is:

```lean
rootValues := root_values rootMemory
```

[inferred] Prefer removing the redundant `SemanticRows.rootValues` field and
using this exact replacement for `root_refines_of_rows`:

```lean
theorem root_refines_of_rows (rows : SemanticRows) : RootRefines :=
  root_function_assembly_of_progress_memory
    (rows.rootProgress emit_refines (scan_refines_of_rows rows))
    (rows.rootMemory emit_refines (scan_refines_of_rows rows))
```

[observed] That exact expression was Lean-checked against the current
`SemanticRows` in `raw/RootValuesAudit.lean`. It does not reference rootValues.

[inferred] Update SPLIT.md's root-values row to “derived from rootMemory” and
the existing audit's residual-row count from nine to eight if the redundant
field is removed. Add the three exported theorem names above to the existing
audit's result-cone list. These shared changes are deliberately left to the
orchestrator, as the lane ownership instruction requires.

[inferred] Independent remaining cost for root-values: zero after this assembly
change. The already assigned `rootMemory` remains open with SPLIT.md's existing
45–120 lane-minute estimate; this lane does not revise that estimate. No
standalone root-values simulation is needed by the reduced assembly.

## Files and verification

[observed] Final files:

- `RootValuesObservation.lean` (57 lines): checked count projection, exact
  return-bundle reconstruction, and equality across successful observations.
- `RootValues.lean` (49 lines): formals/cells and existing-memory-row assembly.
- `V2-ROOT-VALUES-NOTES.md`: this handoff.

[observed] Commands run from `validator-s4shape/` unless stated otherwise;
Lean used `LEAN_NUM_THREADS=1`, foreground execution, one Lean process at a
time, and the package's 30,000 MB heap cap for new modules. Logs/probes are
ignored under `raw/`.

| Verification command | Result |
|---|---|
| `lake build S4Shape.V2.RootValuesObservation --log-level=error` | Pass, 551 jobs; actual observer and BitVec proof |
| `lake build S4Shape.V2.RootValues --log-level=error` | Pass, 557 jobs; all three exported theorems |
| `lake env lean -M 30000 raw/RootValuesAudit.lean` | Pass; seven result cones, zero admissions; only propext/Classical.choice/Quot.sound; exact current assembly term checks |
| `lake build --log-level=error` | Pass, 4,446 jobs; unchanged canonical V2 default audit |
| `lake build --log-level=error` in `validator/` | Pass, 4,394 jobs; unchanged S3.Axioms rebuilt and passed (195 s) |
| `npm run check` at repo root | Pass, 4.96 s; seven budget categories, 22/22 regressions, issue format, 127 LLP docs / 2,735 refs / 4,632 files, zero errors or unchecked refs |
| `git diff --check` | Pass; no tracked diff |
| `git diff --exit-code -- validator showcase/lexer/fragment/ir validator-s4homes showcase/lexer/arm-d/image` | Pass; all protected source/image paths unchanged |
| Python inventory of both new Lean sources | Pass; 49/57 lines, no trailing whitespace, source caps and admission-source checks |

[observed] The repository gate sees tracked files only. The new files are
untracked because the user prohibited staging. The orchestrator must rerun the
gate after adding them. The targeted Lean builds and seven-cone audit include
the new files already.

## Development attempts and decisions

[observed] Initial probes evaluated the transformed tail, then direct
`snapshot_rfl`/`rfl` certification failed on opaque constructor operations.
An explicit compaction-fold equation built; small probes isolated opaque
`String.startsWith` reduction and the `reprStr` formatter inside Rewrite.same.
No whole-function decide/native normalization was used. One erroring foreground
build was interrupted; sampled resident memory was 1.402 GB. A later S3 build
sample was 0.220 GB. These are samples, not claimed peak measurements.

[observed] A conditional scalar-tail executor and a seven-stage frozen-path
transport assembly built successfully, as did a total expression comparator
with `exprEq a b = true ↔ a = b`. They were all removed once the stronger
existing memory row was recognized. None is a final dependency or a new open
interface request. Other failed development builds were syntax/namespace,
constructor-injectivity, and BitVec.setWidth simplification errors; all final
proofs were rebuilt and audited after correction. A shell `ps` attempt was
sandbox-denied; libproc sampled only verified lane processes. One log-read
command used an incorrect working directory and was corrected.

[inferred] Decisions beyond the brief: derive the row from the existing
observation/effect conjuncts instead of buying a second loop simulation; retain
only the two small final modules; leave all shared assembly/audit/doc edits to
the orchestrator. The proof introduces no weaker observation relation and no
additional entry assumption.

## Milestones

[observed] UTC timestamps from `date -u`:

| Milestone | UTC |
|---|---|
| Start | `2026-10-26T01:30:51Z` |
| Final root-values implication built; obsolete scaffolding removed | `2026-10-26T01:57:31Z` |
| Seven-cone audit, V2 default, repository check recorded | `2026-10-26T01:59:11Z` |
| Proof work stopped | `2026-10-26T02:00:52Z` |
| S3 default build passed; all required verification complete | `2026-10-26T02:03:27Z` |
| End / handoff | `2026-10-26T02:03:47Z` |

[observed] The one-hour reassessment and two-hour proving cutoff were not
reached. Closed: observation/value implication, formal/owned-cell equality from
existing effects, and reduced root assembly. Open: rootMemory, rootProgress,
and the other pre-existing lanes. No new sub-row estimate is required.
