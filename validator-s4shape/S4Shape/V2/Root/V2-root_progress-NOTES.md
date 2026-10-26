# V2 root_progress lane

[observed] The requested row is not closed. Its current interface admits an
arbitrary variant task list, and is inconsistent with the planned entry row.
This is checked by Lean, not an inferred optimizer counterexample.

## Closed results

[observed] `ProgressObstruction.lean` proves:

```lean
RootProgress.entry_transport_not_root_completes : EntryTransport → ¬ RootCompletes
```

[observed] `EntryPair` and `PoolsReady` constrain frames, cells and memory but
not `d.todo`. `entryPair_todo` preserves every entry fact while replacing that
list by a single false guard. `failing_run_not_returned` proves that no fuel
returns from this configuration. `root_completes_excludes_entry` derives False
from any admissible pair and the current `RootCompletes`. Canonical V2 coverage
at length zero supplies nonvacuity when `EntryTransport` is supplied.

[observed] `ProgressAudit.lean` additionally proves:

```lean
RootProgress.current_rows_inconsistent : StaticRows → ¬ SemanticRows
```

[observed] This uses the closed emit/ident refinements and existing scan
assembly to instantiate the proposed root row. The defect concerns the
proposed shape row conjunction; it changes neither frozen IR nor S3's theorem.

[observed] `Progress.lean` proves `frozen_completion` using
`Validator.S3.source_completion`, including actual return, checked observation,
safe access and immutable bytes. It also proves checked observation from
explicit returned-bundle bounds and initialized-prefix facts.

[observed] `ProgressEntry.lean` proves:

```lean
RootProgress.started_of_entry :
  entryStart shapeProgram a m = .ok d →
    RootProgress.Started d ∧ d.callers = []
```

[observed] Here `Started d` is exactly `d.todo = [.stmt shapeRoot.body]`.
It follows from the existing generic entry theorem and V2's proved function
lookup, without normalizing the optimizer or assuming successful execution.

## Interface requests

[inferred] Required repair, for the orchestrator to make in shared files:

1. In `V2/RootSplit.lean`, change `RootCompletes`'s result predicate to
   `d.todo = [.stmt shapeRoot.body] → Nonempty (RootRuns af av c d)`.
   This is exactly the new `RootProgress.StartedRootCompletes` definition.
2. In `V2/Local.lean`, add the same premise after `PoolsReady` in `RootRefines`.
   In `root_function_assembly`, introduce it and pass it to `complete`.
   The existing values/memory rows need no additional premise: they already
   quantify over actual `RootRuns` witnesses.
3. In `V2/Composition.lean`, import `V2.Root.ProgressEntry` and supply
   `(RootProgress.started_of_entry a m d startV).1` to the root call.
   `EntryTransport` already supplies `startV`; no canonical caller requirement
   or entry transport obligation is added.
4. Update the obstruction audit when repairing these definitions: its
   `current_rows_inconsistent` result deliberately describes the old interface.
   Keep the arbitrary-task counterexample as historical evidence if useful.

[observed] No shared definition or assembly file was changed by this lane.
There is currently no sound replacement expression that discharges the
original `SemanticRows.rootProgress` field with the intended entry row.

## Proved replacement assembly and open sub-rows

[observed] `RootProgress.root_progress_of_replay_rows` proves:

```lean
RootProgress.Rows → EmitRefines → ScanRefines →
  RootProgress.StartedRootCompletes
```

[observed] `Rows` has three explicit fields. All share the exact existing
`AtRootEntries` hypotheses, plus `Started d`. The `VariantRun` witness contains
the actual fuel, result, returned values, run equality and return equality;
the protection and output rows quantify over that same execution.

| Residual field | Exact payload after emit/scan refinements | Estimate |
|---|---|---:|
| `execution` | For every `frozen : FrozenRun af c`, produce `Nonempty (VariantRun av d)` | 60–120 min |
| `protection` | For every `variant : VariantRun av d`, prove `AccessSafe shapeProgram av variant.fuel d` and `ImmutablePreserved shapeProgram av d.state.mem variant.result.config.state.mem` | 30–75 min |
| `output` | For every such variant, produce natural `ntok,nref,consumed`, exact return `[u64 ntok,u64 nref,u64 consumed]`, `ntok ≤ av.tokenCapacity`, `nref ≤ 20`, `consumed ≤ av.n`, and `observedInitialized ... ntok nref = true` | 30–60 min |

[inferred] Estimates are revised lane estimates, total 120–255 minutes after
interface repair. Finite replay must still account for both actual cleanup
passes and lift emit/scan refinements at the frozen call sites. This lane has
not proved that replay, its prefix safety, or output readiness.

[observed] `source_complete_of_started_root` connects the corrected progress
predicate plus existing `EntryTransport` directly to `SourceComplete
shapeProgram`. Root value/memory agreement remains necessary for frozen
observation equality and the canonical headline; this theorem does not replace
those rows or introduce a new refinement relation.

## Decisions

[inferred] The lane chose to prove the interface obstruction before attempting
cleanup simulation, expose the missing task premise only in a separate row
predicate, and split repaired progress into execution/protection/output.
It reused S3 completion and separated the entry lemma so shared composition
can import it without an import cycle. These are lane choices, not decisions
attributed to ccheever. No shared files, frozen IR, compiler, image, S3 theorem,
gate, tracked issue or deployed receipt changed.

## Verification and timestamps

[observed] Start (`date -u`): `2026-10-26 01:30:42 UTC`.
Obstruction plus entry-row contradiction built by `01:34:47 UTC`.
Replacement assembly and audit built by `01:40:36 UTC`.
Proof work stopped and final direct audit passed at `01:42:22 UTC`.
The one-hour checkpoint and two-hour stop were not reached; proof work ended
early because of the checked interface obstruction.

[observed] Final verification completed `2026-10-26 01:47:55 UTC`.
All Lean commands run in `validator-s4shape/` unless stated,
foreground, with `LEAN_NUM_THREADS=1` and a 30,000 MB heap cap. No whole-root
normalization, subagent, held-out input, staging, commit or remote command was
used. New files remain untracked under the lane's explicit no-staging rule;
the orchestrator must rerun the tracked-file gate after adding them.

| Command | Result |
|---|---|
| `lake build S4Shape.V2.Root.ProgressObstruction` | Pass, 551 jobs initially; expanded entry-transport contradiction passes, 4,167 jobs |
| `lake build S4Shape.V2.Root.Progress --log-level=error` | Pass, 2,640 jobs; initial output lemma needed an explicit dependent-bitvector reduction, corrected before passing |
| `lake build S4Shape.V2.Root.ProgressAudit --log-level=error` | Pass, final 4,359 jobs |
| `lake env lean -M 30000 S4Shape/V2/Root/ProgressAudit.lean` | Pass; 11 checked cones, zero admissions; both printed headline sets exactly `propext`, `Classical.choice`, `Quot.sound` |
| Default `lake build --log-level=error` | Pass, 4,446 jobs; existing canonical V2 audit |
| Default `lake build --log-level=error` in unchanged `validator/` | Pass, 4,394 jobs; final S3 axiom audit rebuilt in 238 s |
| `npm run check` in repo root | Pass, 6.47 s: 7 budget categories, 22/22 regressions, issues, 127 LLP docs / 2,737 refs / 4,635 files, zero errors/unchecked |
| `git diff --check` | Pass |
| `git diff --exit-code -- validator showcase/lexer/fragment/ir validator-s4homes validator-s4shape/S4Shape/V2/{Local,RootSplit,Attempt,Composition}.lean` | Pass; frozen/canonical/shared files unchanged |
| Inline Python cap, trailing-whitespace and final-newline check | Pass; four new Lean files, largest 163 lines |

[observed] `ps` was denied by the sandbox. A read-only libproc sample of all
visible Lean/lake processes found the two visible Lean RSS values 0.187 and
0.330 GiB; no process was interrupted. No exact peak-RSS claim is made.

[observed] Files created: `Root/Progress.lean`, `Root/ProgressEntry.lean`,
`Root/ProgressObstruction.lean`, `Root/ProgressAudit.lean`, and this note, all
under `S4Shape/V2/`. No tracked source file changed. The exact canonical
parameter-free headline and the requested original root row remain open;
the old row conjunction has the checked inconsistency described above.

[observed] Lane end (`date -u`): `2026-10-26 01:48:36 UTC`. No staging or commit.
