# sc-s4r3data — completed data row

[observed] `Validator.Lower.FragmentV1.S4Homes.R3.data_steps` is proved with the
exact `R3/Contracts.lean` interface. Its closure, and each of `Data.assign_step`,
`Data.load_step`, and `Data.store_step`, has exactly `propext`, `Classical.choice`,
and `Quot.sound`. No sub-row admission remains. `ExpressionCorrect` is assumed
as required; no expression-correctness theorem is proved in this lane.

## Files and integration

[observed] Changed only [`../Data.lean`](../Data.lean). Added the 60 Lean modules
listed in the verification table below, plus this requested report, all under
`S4Homes/R3/Data/`. The 61 Lean files total 6,434 lines; the largest is 262 lines.
No shared interface, other row, frozen IR, S3 source, receipt, image, package
configuration, staging area, or commit was changed.

[observed] Existing `R3Steps.lean` already supplies this theorem to
`statement_steps_of_cases`, so no wiring edit is needed. The exact R3 line in
`Attempt.lean` is already:

```lean
  exact R3.step_simulates p candidate image compiled homes
```

## Proof and reuse

[observed] The final proof transports S3's
`Simulation/Statements/Data/{Assignment,Load,Store,Step}.lean` composition.
It reuses source-step/access inversion, source control trees and their key
uniqueness, byte/slot separation, scalar-read canonicalization, compact memory
execution, shared resolver results, and `Word.Segment` composition.

[observed] Existing R3 helpers used include `Representation`'s PC-only execution
and relabeling, `HomeTransport.writeHomeCode` and `writeHome_recipe`, `ReadOnly`'s
complete relation preservation and access-log transport, `RecipeSyntax`,
`Functions`, `Resolution`, and `ResolverTransport`. `HomeRead` remains imported
at the home boundary; no undefined-home initialization is inferred from it.

[observed] The changed semantic leaves are fully proved:

- `HomeWrite` establishes all eight canonical bits and actual initialization
  from arbitrary destination memory, including indirect ancestor slots.
- `CellWrite` updates every borrowed alias. It preserves `suspendedRegisters`
  using initialization monotonicity, not equality with the old initialized map.
- `RegisterWrite`, `MemoryFrame`, and `PublicRelation` explicitly preserve
  `suspendedRegisters`; read-only and control changes use existing transports.
- `Stream` proves that symbolic resolution and concrete encoding use the same
  code extent and pool offsets. `ExpressionSlice` independently resolves actual
  configured expression slices; it makes no semantic evaluation claim.
- `Entry` derives the actual current statement PC from configured subtree
  extraction and unique source keys. `Continuation` executes enclosing sequence,
  conditional and loop joins and retains the full source tail through function end.

## Decisions and open work

[inferred] Local choices beyond the brief: use namespace `R3.Data` and small
modules, factor actual configured stream/metadata extraction independently of
legacy certificates, and derive allocation/scalar facts directly from configured
compilation. The temporary two-sub-row checkpoint was discharged in this session.
No directional or specification change was made.

[observed] Interface requests: none. Open obligations in `data_steps`: none.
The complete R3/S4 headline still depends on other lanes' admissions; this report
claims only the assigned data row. No held-out input or timing was used.

## UTC milestones

[observed] Recorded with `date -u`:

| Milestone | UTC |
| --- | --- |
| Start | `2026-10-25T22:24:14Z` |
| Plan | `2026-10-25T22:24:49Z` |
| Exact expression slice closed | `2026-10-25T22:42:16Z` |
| Data row split into proved assembly over `statement_entry` and `resume_data` | `2026-10-25T22:43:59Z` |
| Statement-entry sub-row closed | `2026-10-25T22:52:53Z` |
| Continuation sub-row closed | `2026-10-25T22:54:38Z` |
| **Data row closed, standard axiom set** | **`2026-10-25T22:54:53Z`** |
| **End** | **`2026-10-25T23:01:36Z`** |

[observed] The earlier commentary's `22:44:15Z` split time was an estimate;
`22:43:59Z` above is the actual command timestamp. The attempt finished before
its one-hour reassessment and two-hour stop, so neither checkpoint was reached.

## Verification

[observed] Every module below was built separately, in dependency order, in the
foreground from `validator-s4homes/`: **61/61 successful exits**, no concurrent
Lean invocation in this final sweep. Job counts include warm dependencies.

| Module / file | Command | Result |
| --- | --- | --- |
| [`S4Homes.R3.Data.Build`](Build.lean) | `lake build S4Homes.R3.Data.Build` | pass; 688 jobs |
| [`S4Homes.R3.Data.ControlBuild`](ControlBuild.lean) | `lake build S4Homes.R3.Data.ControlBuild` | pass; 689 jobs |
| [`S4Homes.R3.Data.Metadata`](Metadata.lean) | `lake build S4Homes.R3.Data.Metadata` | pass; 690 jobs |
| [`S4Homes.R3.Data.DataMetadata`](DataMetadata.lean) | `lake build S4Homes.R3.Data.DataMetadata` | pass; 691 jobs |
| [`S4Homes.R3.Data.NodeKeys`](NodeKeys.lean) | `lake build S4Homes.R3.Data.NodeKeys` | pass; 699 jobs |
| [`S4Homes.R3.Data.FunctionNodes`](FunctionNodes.lean) | `lake build S4Homes.R3.Data.FunctionNodes` | pass; 700 jobs |
| [`S4Homes.R3.Data.Contains`](Contains.lean) | `lake build S4Homes.R3.Data.Contains` | pass; 690 jobs |
| [`S4Homes.R3.Data.Substatements`](Substatements.lean) | `lake build S4Homes.R3.Data.Substatements` | pass; 701 jobs |
| [`S4Homes.R3.Data.FunctionContext`](FunctionContext.lean) | `lake build S4Homes.R3.Data.FunctionContext` | pass; 688 jobs |
| [`S4Homes.R3.Data.FunctionExtraction`](FunctionExtraction.lean) | `lake build S4Homes.R3.Data.FunctionExtraction` | pass; 704 jobs |
| [`S4Homes.R3.Data.Allocation`](Allocation.lean) | `lake build S4Homes.R3.Data.Allocation` | pass; 1098 jobs |
| [`S4Homes.R3.Data.Context`](Context.lean) | `lake build S4Homes.R3.Data.Context` | pass; 1103 jobs |
| [`S4Homes.R3.Data.Syntax`](Syntax.lean) | `lake build S4Homes.R3.Data.Syntax` | pass; 1225 jobs |
| [`S4Homes.R3.Data.GlobalNodes`](GlobalNodes.lean) | `lake build S4Homes.R3.Data.GlobalNodes` | pass; 1235 jobs |
| [`S4Homes.R3.Data.Resolver`](Resolver.lean) | `lake build S4Homes.R3.Data.Resolver` | pass; 1226 jobs |
| [`S4Homes.R3.Data.Stream`](Stream.lean) | `lake build S4Homes.R3.Data.Stream` | pass; 1227 jobs |
| [`S4Homes.R3.Data.StatementExtraction`](StatementExtraction.lean) | `lake build S4Homes.R3.Data.StatementExtraction` | pass; 1233 jobs |
| [`S4Homes.R3.Data.Shape`](Shape.lean) | `lake build S4Homes.R3.Data.Shape` | pass; 1227 jobs |
| [`S4Homes.R3.Data.Entry`](Entry.lean) | `lake build S4Homes.R3.Data.Entry` | pass; 1240 jobs |
| [`S4Homes.R3.Data.Branch`](Branch.lean) | `lake build S4Homes.R3.Data.Branch` | pass; 1227 jobs |
| [`S4Homes.R3.Data.ControlRoute`](ControlRoute.lean) | `lake build S4Homes.R3.Data.ControlRoute` | pass; 1230 jobs |
| [`S4Homes.R3.Data.Embedded`](Embedded.lean) | `lake build S4Homes.R3.Data.Embedded` | pass; 1231 jobs |
| [`S4Homes.R3.Data.ContinuationBuild`](ContinuationBuild.lean) | `lake build S4Homes.R3.Data.ContinuationBuild` | pass; 1232 jobs |
| [`S4Homes.R3.Data.ConditionalContinuation`](ConditionalContinuation.lean) | `lake build S4Homes.R3.Data.ConditionalContinuation` | pass; 1233 jobs |
| [`S4Homes.R3.Data.LoopContinuation`](LoopContinuation.lean) | `lake build S4Homes.R3.Data.LoopContinuation` | pass; 1234 jobs |
| [`S4Homes.R3.Data.FunctionContinuation`](FunctionContinuation.lean) | `lake build S4Homes.R3.Data.FunctionContinuation` | pass; 1241 jobs |
| [`S4Homes.R3.Data.Continuation`](Continuation.lean) | `lake build S4Homes.R3.Data.Continuation` | pass; 1247 jobs |
| [`S4Homes.R3.Data.Trace`](Trace.lean) | `lake build S4Homes.R3.Data.Trace` | pass; 689 jobs |
| [`S4Homes.R3.Data.ExpressionTrace`](ExpressionTrace.lean) | `lake build S4Homes.R3.Data.ExpressionTrace` | pass; 690 jobs |
| [`S4Homes.R3.Data.ExpressionSlice`](ExpressionSlice.lean) | `lake build S4Homes.R3.Data.ExpressionSlice` | pass; 1229 jobs |
| [`S4Homes.R3.Data.Ownership`](Ownership.lean) | `lake build S4Homes.R3.Data.Ownership` | pass; 1099 jobs |
| [`S4Homes.R3.Data.CellAddress`](CellAddress.lean) | `lake build S4Homes.R3.Data.CellAddress` | pass; 1100 jobs |
| [`S4Homes.R3.Data.CellUpdate`](CellUpdate.lean) | `lake build S4Homes.R3.Data.CellUpdate` | pass; 1101 jobs |
| [`S4Homes.R3.Data.HomeGeometry`](HomeGeometry.lean) | `lake build S4Homes.R3.Data.HomeGeometry` | pass; 1102 jobs |
| [`S4Homes.R3.Data.CellWrite`](CellWrite.lean) | `lake build S4Homes.R3.Data.CellWrite` | pass; 1103 jobs |
| [`S4Homes.R3.Data.HomeWrite`](HomeWrite.lean) | `lake build S4Homes.R3.Data.HomeWrite` | pass; 1106 jobs |
| [`S4Homes.R3.Data.RegisterWrite`](RegisterWrite.lean) | `lake build S4Homes.R3.Data.RegisterWrite` | pass; 1107 jobs |
| [`S4Homes.R3.Data.WriteExecution`](WriteExecution.lean) | `lake build S4Homes.R3.Data.WriteExecution` | pass; 1109 jobs |
| [`S4Homes.R3.Data.Home`](Home.lean) | `lake build S4Homes.R3.Data.Home` | pass; 1115 jobs |
| [`S4Homes.R3.Data.Assignment`](Assignment.lean) | `lake build S4Homes.R3.Data.Assignment` | pass; 1263 jobs |
| [`S4Homes.R3.Data.Memory`](Memory.lean) | `lake build S4Homes.R3.Data.Memory` | pass; 687 jobs |
| [`S4Homes.R3.Data.MemoryFrame`](MemoryFrame.lean) | `lake build S4Homes.R3.Data.MemoryFrame` | pass; 1104 jobs |
| [`S4Homes.R3.Data.Buffer`](Buffer.lean) | `lake build S4Homes.R3.Data.Buffer` | pass; 1237 jobs |
| [`S4Homes.R3.Data.Access`](Access.lean) | `lake build S4Homes.R3.Data.Access` | pass; 1238 jobs |
| [`S4Homes.R3.Data.AddressSyntax`](AddressSyntax.lean) | `lake build S4Homes.R3.Data.AddressSyntax` | pass; 1241 jobs |
| [`S4Homes.R3.Data.Scratch`](Scratch.lean) | `lake build S4Homes.R3.Data.Scratch` | pass; 1243 jobs |
| [`S4Homes.R3.Data.PublicRelation`](PublicRelation.lean) | `lake build S4Homes.R3.Data.PublicRelation` | pass; 1245 jobs |
| [`S4Homes.R3.Data.FieldStore`](FieldStore.lean) | `lake build S4Homes.R3.Data.FieldStore` | pass; 1247 jobs |
| [`S4Homes.R3.Data.Spill`](Spill.lean) | `lake build S4Homes.R3.Data.Spill` | pass; 1233 jobs |
| [`S4Homes.R3.Data.Temporary`](Temporary.lean) | `lake build S4Homes.R3.Data.Temporary` | pass; 1253 jobs |
| [`S4Homes.R3.Data.Support`](Support.lean) | `lake build S4Homes.R3.Data.Support` | pass; 689 jobs |
| [`S4Homes.R3.Data.AddressCode`](AddressCode.lean) | `lake build S4Homes.R3.Data.AddressCode` | pass; 1245 jobs |
| [`S4Homes.R3.Data.Address`](Address.lean) | `lake build S4Homes.R3.Data.Address` | pass; 1246 jobs |
| [`S4Homes.R3.Data.FieldLoad`](FieldLoad.lean) | `lake build S4Homes.R3.Data.FieldLoad` | pass; 1248 jobs |
| [`S4Homes.R3.Data.LoadShape`](LoadShape.lean) | `lake build S4Homes.R3.Data.LoadShape` | pass; 1251 jobs |
| [`S4Homes.R3.Data.StoreShape`](StoreShape.lean) | `lake build S4Homes.R3.Data.StoreShape` | pass; 1261 jobs |
| [`S4Homes.R3.Data.EndNode`](EndNode.lean) | `lake build S4Homes.R3.Data.EndNode` | pass; 1252 jobs |
| [`S4Homes.R3.Data.Load`](Load.lean) | `lake build S4Homes.R3.Data.Load` | pass; 1277 jobs |
| [`S4Homes.R3.Data.Store`](Store.lean) | `lake build S4Homes.R3.Data.Store` | pass; 1288 jobs |
| [`S4Homes.R3.Data.Steps`](Steps.lean) | `lake build S4Homes.R3.Data.Steps` | pass; 1290 jobs |
| [`S4Homes.R3.Data`](../Data.lean) | `lake build S4Homes.R3.Data` | pass; 1291 jobs |

[observed] Other verification commands:

| Command | Result |
| --- | --- |
| `lake env lean /tmp/sc-s4r3data-audit.lean` (`validator-s4homes/`) | pass; exact public type checks; axiom whitelist passes for the row and all three cases, 4/4 |
| `lake build S4Homes.R3Steps` (`validator-s4homes/`) | pass, 1,328 jobs; other rows correctly keep `sorryAx` visible in the complete R3 assembly |
| `lake build` (`validator/`, final default S3 check) | pass, 4,394 jobs; exact admission audit 0; 26,632 reachable declarations / no project overrides; 127 owned declarations / no direct admissions or added axioms; 1,501 Lean sources checked |
| `python3 -I showcase/lexer/arm-d/check_literal.py` | pass; unchanged 17,785 words / 71,140 bytes; SHA-256 `af972a8a11b41b749a3e1d48ffbc914c55ba2e3758b9de1dc07544c9f3bee9f9` |
| `npm run check` | pass, 22/22 cap regressions; issue format passes; 127 LLP docs / 2,264 refs / 4,144 tracked files; 0 errors, 0 unchecked; 4.76 s |
| Python direct source/scope assertions | pass, 61 Lean files; 6,434 lines; maximum 262; no admission, added axiom, `native_decide`, or trailing whitespace; only owned tracked file changed |
| `git diff --check` | pass |

[observed] The repository gate sees tracked files only. Lane rules prohibit
`git add`; the orchestrator must stage the new files and rerun it. All new Lean
modules were directly built, and the source cap/whitespace/scope check included
them without staging.

[observed] Development verification included ordinary syntax/type/projection
errors while adapting S3; all targeted modules subsequently passed the final
sweep above. Two early launches from the repository root (`Ownership` and
`CellWrite`) exited before proof elaboration and were rerun from the sibling
package. One early command targeted `Build` and `Syntax` together; later builds
were issued individually, and the final sweep serialized every module. No
unresolved failed verification remains.

[observed] All Lean/Lake invocations ran in foreground shells. No detached job,
raw monitor, clean, cache removal, subagent, remote command, staging operation,
or commit was used. The sandbox denied `ps -o pid,rss,comm -p 3441`, so no peak
RSS result is claimed. No memory-limit interruption occurred. New verification
artifacts and logs are confined to `/tmp`; no new repository process apparatus
was installed.
