# Control row report

[observed] `STune.Split.Control.proof : STune.Split.ControlRow` is closed in
[Proof.lean](Proof.lean), compiled by Lean, and independently checked with
`#print axioms`. Its complete axiom list is `propext`, `Classical.choice`,
`Quot.sound`. Sources: the successful `STune.Split.Control.Proof` build at
08:57:01 UTC and the independent axiom check at 08:57:33 UTC on 2026-10-29.

```lean
import STune.Split.Control.Proof
#check STune.Split.Control.proof
#print axioms STune.Split.Control.proof
```

[observed] The theorem proves both frozen conjuncts for every `Run`: the actual
projected target trace is `Word.Located tunedImage run.tuned run.target`, and
its final PC is `run.target.entry.machine.x 30`. There are no remaining
premises for this row. The theorem imports no other `STune.Split.<Row>`
directory. All 86 local Lean modules belong to its import closure.

[observed] All source and documentation changes are confined to this directory:
86 recovered or new Lean modules (5,155 lines), the updated [README.md](README.md),
and this report. The largest source is `SourceFormFacts.lean`, 175 lines.
Existing frozen files, other packages, the S2 specification, image words, and
certificates are untouched. No files were staged or committed.

## Verification

[observed] All final checks below passed on 2026-10-29. Lake/Lean commands ran
from `validator-tune` with `LAKE_JOBS=1 LEAN_NUM_THREADS=1`. The sequential
runner monitored the current command's descendants and would stop a process
above 40,000,000,000 bytes RSS; no memory stop was needed.

| Command | Result |
| --- | --- |
| `lake --log-level=error build STune.Split.Control.Proof` | Pass; 8,273 dependency jobs, including all 86 local modules. |
| `lake build` | Pass; 8,200 dependency jobs for the unchanged default targets. |
| `lake env lean -M 30000 /private/tmp/sc-tune-control-axioms.lean` | Pass; theorem type is `ControlRow`; exactly the three standard axioms above. |
| `lake env lean -M 30000 STune/Audit.lean` | Pass; 1,506 owned declarations, 1,196 theorems, 134 source files, 0 admissions, no added axioms, 61,775 reachable declarations, no execution overrides. |
| `lake env lean -M 30000 /private/tmp/sc-tune-control-audit.lean` | Pass; with `Control.Proof` imported, 3,656 owned declarations and 3,001 theorems, 0 admissions or added axioms. Additional traversal of the closed control proof: 60,257 reachable declarations, no project execution overrides. |
| `npm run check` (repository root) | Pass in 6.17 seconds; seven budget categories, 22/22 caps regression tests, issue formatting, 129 LLP documents, 7,209 references in 9,822 files, 0 errors or unchecked references. |
| `git diff --check` (repository root) | Pass, including the README change. |
| Local source/import supplement | Pass; 86/86 local modules reachable, no missing local imports, no import of another tune row, no over-cap source, no trailing whitespace or missing final newline. |
| Frozen-file SHA-256 comparison | Pass; four exact digests below match the initial snapshot. |

[observed] The temporary axiom file contains the three-line import/check above.
The enhanced audit prepends `import STune.Split.Control.Proof` to an exact copy
of the existing package audit and adds a dependency traversal rooted at the
closed theorem, checking project `implemented_by` and `extern` overrides.
Neither audit source nor package configuration was edited. The package audit's
printed sentence about "exactly four" remaining rows is frozen status prose;
its default imports do not include this new proof. Its direct run did scan all
134 source files. The enhanced run audits the new imported declarations too.

[observed] `npm run check` inspects tracked files. The new Lean modules and this
report remain untracked as requested; the orchestrator must rerun that check
after staging. Lean compilation, the direct source audit, and the local
supplement included the new Lean files already. The final supplement checked
all 88 local files with zero scope or whitespace errors. Git reports 87 changed
or untracked paths: this report is locally ignored by the shared repository
`info/exclude` rule `REPORT.md`. The orchestrator must explicitly include this
report when staging; this lane did not alter that exclusion rule.

## Proof and local choices

[inferred] The following implementation choices were made locally rather than
specified by the brief. Each is realized by kernel-checked definitions and
proofs in the named modules; none changes the frozen proposition.

- `Source`, `SourceCursor`, and `History` adapt the closed clean-layer control
  proof and `SClean.Split.Values.returning_paths_unique` to the exact source
  trace carried by the frozen tune `Run`. Actual prefix history retains the
  clean-layer provenance invariant. Importing clean-layer proofs was expressly
  allowed; no other tune row is used.
- `LiveProposal` proposes live scalar demands along actual BL destinations and
  all possible saved continuations at RET. The existing symbolic call summary
  could not establish machine equality at actual callee entry: an exploratory
  check found 17 blocks needing registers omitted by that summary. That was a
  failed proposed invariant, not a refutation of `ControlRow`. The replacement
  elaborator is untrusted proposal generation, quoted into ordinary literal
  data. `ReplayFacts` kernel-checks every use; no evaluator result is accepted
  as a theorem and no execution override is installed.
- `Replay` independently checks incoming scalar equality, Boolean predicates,
  and flags across actual edges. `DataHolds` excludes LR from scalar equality;
  `ReturnOrigin` instead relates the common caller return or the paired source
  and target continuation PCs. `Links`, `SavedRows`, and `ControlRows` preserve
  those code origins through actual calls, saved-link writes/reads, and returns.
- `SourceReads`, `SourceDomain`, and `SourceStores` prove the local memory facts
  needed for control without assuming `SafetyRow`, `MemoryRow`, or `ValuesRow`.
  They reuse independently admitted clean placements for caller read provenance
  and the guarded pool bound. `Bytes` and `StoreHeap` compare ordinary caller
  bytes and the common 312-byte pool/padding tail, retaining separately related
  saved-link words. Loads and stores interpret source and target addresses and
  values before sharing the resulting symbolic data term.
- `Equality` supplies reflexive/lawful equality proofs for the existing Arm64
  and symbolic expression comparators. It does not replace those comparators.
- `Row`, `Graph`, and `Trace` replay the actual instruction family, carry the
  checked block cursor, and induct on the source trace even when projection
  stutters. An outside-code host PC excludes any instruction after host return.
- The finite kernel checks are split into linear dependency chains to bound
  memory and make corrected helper proofs reusable: 16 `ReplayFacts/G*`
  modules cover 964 blocks, and 12 `FlowFacts/G*` modules cover all 6,027 source
  instruction sites. Monolithic replay compilation was interrupted voluntarily
  before replacing it with this arrangement; it did not fail a proof check.

[observed] The recovered untracked helpers were read, repaired, and built.
Superseded untracked `BooleanCheck.lean` and `BooleanFacts.lean` were removed;
reusable Boolean semantics now live in `BooleanTerms.lean` and combined replay
checks cover their obligations. Temporary `CallProbe.lean` and
`ReplayProbe.lean` were removed after diagnosis. They are not dependencies of
the closed proof. No frozen or previously tracked source was removed.

## Timings

[observed] All times below are UTC on 2026-10-29. The timestamp column records
`date -u` checkpoints; the next column records actual compiler completion where
that preceded the checkpoint. The deadline was 14:00 UTC. Work resumed at
07:09:10 UTC; the proof closed before the deadline, satisfying the early-stop
condition after the required verification and report.

| `date -u` checkpoint | Milestone / compiler completion | Elapsed from previous checkpoint |
| --- | --- | --- |
| 07:09:10 | Start; recover inherited work. | 0 |
| 07:59:27 | Recovered generic semantics and first 64 kernel replay blocks; first group completed 07:56:57. Source reads had closed 07:16:19 and source domain/stores 07:30:33–07:30:37. | 50m 17s |
| 08:22:23 | All 964 block replays kernel-checked at 08:19:31; replay-chain build took 19m 54s. | 22m 56s |
| 08:41:17 | Complete semantic instruction dispatch compiled at 08:39:34. | 18m 54s |
| 08:51:09 | Graph and full trace induction compiled; `Trace.lean` completed 08:49:41. | 9m 52s |
| 08:57:16 | All flow facts compiled 08:56:57; closed theorem compiled 08:57:01. | 6m 07s |
| 08:58:59 | All required verification commands completed; enhanced audit ended 08:58:59. | 1m 43s |
| 09:02:35 | Final report and scope/whitespace supplement complete. | 3m 36s |

[observed] The peak recorded descendant RSS was 14,501,281,792 bytes (about
14.50 GB), during `FlowFacts.G10`. The full replay-chain build peaked at
11,611,062,272 bytes. One monolithic replay attempt was deliberately interrupted
at about 11.46 GB to split its work; no command reached the 40 GB lane limit.
The command ledger records 186 invocations: 140 successful, 45 nonzero, and
one intentional interrupt. The nonzero attempts include corrected development
errors and an initial `/usr/bin/time -l` wrapper failing a sandboxed `sysctl`
after compilation. Early attempts to install a process address-space limit or
query processes through `ps` were denied by the sandbox; the successful runner
used macOS libproc to monitor only its own child tree. These were tooling
failures, not kernel counterexamples.

## Remaining work

[observed] This lane's mathematical obligation and required checks are complete.
No control-row obstacle or counterexample remains. There were no timing or
held-out-input experiments and no benchmark claims. Package-wide import and
assembly with the other three row proofs belong to the orchestrator and were
not edited here.

[inferred] Remaining estimate for this control lane: zero proof work. The
orchestrator still needs to stage/review these files, rerun the tracked-file
checks, and integrate the row with the other lanes. No estimate is made for
those other lanes.

## Frozen-file digests

[observed] `shasum -a 256` before and after gives the following unchanged hashes.
An initial final-check command used the nonexistent `STune/Split/Run.lean` path;
it was rerun correctly as `STune/Run.lean` and passed.

| File relative to `validator-tune` | SHA-256 |
| --- | --- |
| `STune/Split/Rows.lean` | `af15bbb2537a0b4f797517efb66e9761bc4f50efa984d2bcfb44be41a7c88a65` |
| `STune/Split/Assembly.lean` | `54a631c3cc69b1277153cf72c721e087ff813ce9e9e48f107aa268e9e765fa60` |
| `STune/Run.lean` | `59998bbe3838061e344f75c5eb5c81ba757def8ff2be1e30f8aa9cdce62faaaf` |
| `STune/Endpoint.lean` | `60876ae0e074978a03ac65f42d556eab5ad3fa40360e063c77868e4a7060bb71` |

## Complete file inventory

[observed] These are the 86 Lean files, all under this report's directory.
The two documentation files changed/created are `README.md` and `REPORT.md`.

| Lean file | Lines |
| --- | --- |
| [ADRRows.lean](ADRRows.lean) | 120 |
| [Address.lean](Address.lean) | 62 |
| [BooleanTerms.lean](BooleanTerms.lean) | 57 |
| [Bytes.lean](Bytes.lean) | 124 |
| [ControlPC.lean](ControlPC.lean) | 92 |
| [ControlRows.lean](ControlRows.lean) | 141 |
| [Cursor.lean](Cursor.lean) | 118 |
| [Entry.lean](Entry.lean) | 52 |
| [Equality.lean](Equality.lean) | 24 |
| [FlowChecks.lean](FlowChecks.lean) | 71 |
| [FlowFacts/G00.lean](FlowFacts/G00.lean) | 23 |
| [FlowFacts/G01.lean](FlowFacts/G01.lean) | 18 |
| [FlowFacts/G02.lean](FlowFacts/G02.lean) | 18 |
| [FlowFacts/G03.lean](FlowFacts/G03.lean) | 18 |
| [FlowFacts/G04.lean](FlowFacts/G04.lean) | 18 |
| [FlowFacts/G05.lean](FlowFacts/G05.lean) | 18 |
| [FlowFacts/G06.lean](FlowFacts/G06.lean) | 18 |
| [FlowFacts/G07.lean](FlowFacts/G07.lean) | 18 |
| [FlowFacts/G08.lean](FlowFacts/G08.lean) | 18 |
| [FlowFacts/G09.lean](FlowFacts/G09.lean) | 18 |
| [FlowFacts/G10.lean](FlowFacts/G10.lean) | 18 |
| [FlowFacts/G11.lean](FlowFacts/G11.lean) | 17 |
| [FlowFacts.lean](FlowFacts.lean) | 50 |
| [Graph.lean](Graph.lean) | 94 |
| [GraphCheck.lean](GraphCheck.lean) | 18 |
| [History.lean](History.lean) | 58 |
| [Incoming.lean](Incoming.lean) | 90 |
| [Initial.lean](Initial.lean) | 114 |
| [Invariant.lean](Invariant.lean) | 79 |
| [Links.lean](Links.lean) | 142 |
| [LiveProposal.lean](LiveProposal.lean) | 75 |
| [LoadRows.lean](LoadRows.lean) | 92 |
| [LocalPredicates.lean](LocalPredicates.lean) | 79 |
| [Meaning.lean](Meaning.lean) | 87 |
| [Memory.lean](Memory.lean) | 77 |
| [MemoryForms.lean](MemoryForms.lean) | 102 |
| [MemoryOps.lean](MemoryOps.lean) | 91 |
| [MemoryReplay.lean](MemoryReplay.lean) | 65 |
| [PCAlgebra.lean](PCAlgebra.lean) | 128 |
| [Partition.lean](Partition.lean) | 85 |
| [Predicates.lean](Predicates.lean) | 136 |
| [PredicatesData.lean](PredicatesData.lean) | 51 |
| [Proof.lean](Proof.lean) | 26 |
| [Replay.lean](Replay.lean) | 50 |
| [ReplayFacts/G00.lean](ReplayFacts/G00.lean) | 26 |
| [ReplayFacts/G01.lean](ReplayFacts/G01.lean) | 18 |
| [ReplayFacts/G02.lean](ReplayFacts/G02.lean) | 18 |
| [ReplayFacts/G03.lean](ReplayFacts/G03.lean) | 18 |
| [ReplayFacts/G04.lean](ReplayFacts/G04.lean) | 18 |
| [ReplayFacts/G05.lean](ReplayFacts/G05.lean) | 18 |
| [ReplayFacts/G06.lean](ReplayFacts/G06.lean) | 18 |
| [ReplayFacts/G07.lean](ReplayFacts/G07.lean) | 18 |
| [ReplayFacts/G08.lean](ReplayFacts/G08.lean) | 18 |
| [ReplayFacts/G09.lean](ReplayFacts/G09.lean) | 18 |
| [ReplayFacts/G10.lean](ReplayFacts/G10.lean) | 18 |
| [ReplayFacts/G11.lean](ReplayFacts/G11.lean) | 18 |
| [ReplayFacts/G12.lean](ReplayFacts/G12.lean) | 18 |
| [ReplayFacts/G13.lean](ReplayFacts/G13.lean) | 18 |
| [ReplayFacts/G14.lean](ReplayFacts/G14.lean) | 18 |
| [ReplayFacts/G15.lean](ReplayFacts/G15.lean) | 11 |
| [ReplayFacts.lean](ReplayFacts.lean) | 22 |
| [Reserved.lean](Reserved.lean) | 35 |
| [Routes.lean](Routes.lean) | 156 |
| [Row.lean](Row.lean) | 85 |
| [RowFrame.lean](RowFrame.lean) | 42 |
| [RowMemory.lean](RowMemory.lean) | 108 |
| [RowScalar.lean](RowScalar.lean) | 84 |
| [SavedRows.lean](SavedRows.lean) | 105 |
| [ScalarOps.lean](ScalarOps.lean) | 84 |
| [ScalarRows.lean](ScalarRows.lean) | 55 |
| [Scalars.lean](Scalars.lean) | 60 |
| [Shape.lean](Shape.lean) | 26 |
| [ShapeChecks.lean](ShapeChecks.lean) | 149 |
| [Source.lean](Source.lean) | 49 |
| [SourceCursor.lean](SourceCursor.lean) | 81 |
| [SourceDomain.lean](SourceDomain.lean) | 78 |
| [SourceFormFacts.lean](SourceFormFacts.lean) | 175 |
| [SourceForms.lean](SourceForms.lean) | 35 |
| [SourceOperands.lean](SourceOperands.lean) | 99 |
| [SourceReads.lean](SourceReads.lean) | 116 |
| [SourceStores.lean](SourceStores.lean) | 58 |
| [StoreHeap.lean](StoreHeap.lean) | 65 |
| [StoreRows.lean](StoreRows.lean) | 40 |
| [Trace.lean](Trace.lean) | 52 |
| [TraceInterface.lean](TraceInterface.lean) | 79 |
| [WriteMeaning.lean](WriteMeaning.lean) | 58 |

## Recorded build and probe commands

[observed] The table aggregates repeated identical commands, showing successful
exit-zero runs, nonzero development runs, and voluntary interrupts. The final
successful proof build checks every surviving local module. Earlier failed
elaborations were repaired; removed diagnostic probes do not supply proof
premises. Full temporary logs and resource records remain in
`/private/tmp/sc-tune-control-log/`. The separate repository commands and source
supplement are described in the verification table above.

| Command | Pass | Nonzero | Interrupted |
| --- | ---: | ---: | ---: |
| `lake -q build STune.Split.Control.Scalars` | 0 | 1 | 0 |
| `lake --log-level=error build STune.Split.Control.Scalars` | 6 | 0 | 0 |
| `lake --log-level=error build STune.Split.Control.Address` | 4 | 0 | 0 |
| `lake --log-level=error build STune.Split.Control.Source` | 3 | 0 | 0 |
| `lake --log-level=error build STune.Split.Control.SourceCursor` | 3 | 0 | 0 |
| `lake --log-level=error build STune.Split.Control.ShapeChecks` | 3 | 0 | 0 |
| `lake --log-level=error build STune.Split.Control.Shape` | 3 | 0 | 0 |
| `lake --log-level=error build STune.Split.Control.SourceFormFacts` | 3 | 0 | 0 |
| `lake --log-level=error build STune.Split.Control.SourceForms` | 3 | 0 | 0 |
| `lake --log-level=error build STune.Split.Control.SourceOperands` | 3 | 0 | 0 |
| `lake --log-level=error build STune.Split.Control.Memory` | 3 | 0 | 0 |
| `lake --log-level=error build STune.Split.Control.SourceReads` | 3 | 5 | 0 |
| `lake --log-level=error build STune.Split.Control.Predicates` | 4 | 0 | 0 |
| `lake --log-level=error build STune.Split.Control.PredicatesData` | 3 | 0 | 0 |
| `lake --log-level=error build STune.Split.Control.Initial` | 5 | 0 | 0 |
| `lake --log-level=error build STune.Split.Control.MemoryOps` | 3 | 0 | 0 |
| `lake --log-level=error build STune.Split.Control.Cursor` | 3 | 1 | 0 |
| `lake --log-level=error build STune.Split.Control.Meaning` | 2 | 0 | 0 |
| `lake --log-level=error build STune.Split.Control.GraphCheck` | 3 | 1 | 0 |
| `lake --log-level=error build STune.Split.Control.SourceDomain` | 1 | 5 | 0 |
| `lake --log-level=error build STune.Split.Control.SourceStores` | 1 | 4 | 0 |
| `lake --log-level=error build STune.Split.Control.FlowChecks` | 3 | 0 | 0 |
| `lake --log-level=error build STune.Split.Control.Bytes` | 2 | 1 | 0 |
| `lake --log-level=error build STune.Split.Control.Links` | 2 | 1 | 0 |
| `lake --log-level=error build STune.Split.Control.Reserved` | 1 | 0 | 0 |
| `lake env lean -M 30000 STune/Split/Control/CallProbe.lean` | 1 | 0 | 0 |
| `lake --log-level=error build STune.Split.Control.LiveProposal` | 3 | 1 | 0 |
| `lake --log-level=error build STune.Split.Control.BooleanCheck` | 1 | 0 | 0 |
| `lake env lean -M 30000 STune/Split/Control/ReplayProbe.lean` | 1 | 1 | 0 |
| `lake --log-level=error build STune.Split.Control.BooleanTerms` | 3 | 0 | 0 |
| `lake --log-level=error build STune.Split.Control.Replay` | 3 | 0 | 0 |
| `lake --log-level=error build STune.Split.Control.ReplayFacts` | 1 | 0 | 1 |
| `lake --log-level=error build STune.Split.Control.ScalarOps` | 1 | 3 | 0 |
| `lake --log-level=error build STune.Split.Control.LocalPredicates` | 1 | 1 | 0 |
| `lake --log-level=error build STune.Split.Control.Incoming` | 1 | 1 | 0 |
| `lake --log-level=error build STune.Split.Control.Partition` | 1 | 2 | 0 |
| `lake --log-level=error build STune.Split.Control.History` | 1 | 0 | 0 |
| `lake --log-level=error build STune.Split.Control.PCAlgebra` | 1 | 1 | 0 |
| `lake --log-level=error build STune.Split.Control.Invariant` | 1 | 0 | 0 |
| `lake --log-level=error build STune.Split.Control.RowFrame` | 1 | 0 | 0 |
| `lake --log-level=error build STune.Split.Control.RowScalar` | 2 | 1 | 0 |
| `lake --log-level=error build STune.Split.Control.MemoryForms` | 2 | 1 | 0 |
| `lake --log-level=error build STune.Split.Control.ReplayFacts.G00` | 1 | 0 | 0 |
| `lake --log-level=error build STune.Split.Control.StoreHeap` | 1 | 1 | 0 |
| `lake --log-level=error build STune.Split.Control.WriteMeaning` | 1 | 1 | 0 |
| `lake --log-level=error build STune.Split.Control.FlowFacts` | 1 | 1 | 0 |
| `lake --log-level=error build STune.Split.Control.MemoryReplay` | 2 | 1 | 0 |
| `lake --log-level=error build STune.Split.Control.Equality` | 1 | 0 | 0 |
| `lake --log-level=error build STune.Split.Control.LoadRows` | 2 | 0 | 0 |
| `lake --log-level=error build STune.Split.Control.StoreRows` | 1 | 1 | 0 |
| `lake --log-level=error build STune.Split.Control.SavedRows` | 2 | 1 | 0 |
| `lake --log-level=error build STune.Split.Control.ADRRows` | 2 | 1 | 0 |
| `lake --log-level=error build STune.Split.Control.ControlRows` | 1 | 0 | 0 |
| `lake --log-level=error build STune.Split.Control.Routes` | 2 | 0 | 0 |
| `lake --log-level=error build STune.Split.Control.ScalarRows` | 2 | 1 | 0 |
| `lake --log-level=error build STune.Split.Control.RowMemory` | 2 | 1 | 0 |
| `lake --log-level=error build STune.Split.Control.Row` | 2 | 1 | 0 |
| `lake --log-level=error build STune.Split.Control.Graph` | 2 | 1 | 0 |
| `lake --log-level=error build STune.Split.Control.Entry` | 1 | 1 | 0 |
| `lake --log-level=error build STune.Split.Control.TraceInterface` | 1 | 2 | 0 |
| `lake --log-level=error build STune.Split.Control.Trace` | 1 | 0 | 0 |
| `lake --log-level=error build STune.Split.Control.FlowFacts.G00` | 1 | 0 | 0 |
| `lake --log-level=error build STune.Split.Control.FlowFacts.G01` | 1 | 0 | 0 |
| `lake --log-level=error build STune.Split.Control.FlowFacts.G02` | 1 | 0 | 0 |
| `lake --log-level=error build STune.Split.Control.FlowFacts.G03` | 1 | 0 | 0 |
| `lake --log-level=error build STune.Split.Control.FlowFacts.G04` | 1 | 0 | 0 |
| `lake --log-level=error build STune.Split.Control.FlowFacts.G05` | 1 | 0 | 0 |
| `lake --log-level=error build STune.Split.Control.FlowFacts.G06` | 1 | 0 | 0 |
| `lake --log-level=error build STune.Split.Control.FlowFacts.G07` | 1 | 0 | 0 |
| `lake --log-level=error build STune.Split.Control.FlowFacts.G08` | 1 | 0 | 0 |
| `lake --log-level=error build STune.Split.Control.FlowFacts.G09` | 1 | 0 | 0 |
| `lake --log-level=error build STune.Split.Control.FlowFacts.G10` | 1 | 0 | 0 |
| `lake --log-level=error build STune.Split.Control.FlowFacts.G11` | 1 | 0 | 0 |
| `lake --log-level=error build STune.Split.Control.Proof` | 1 | 0 | 0 |
| `lake build` | 1 | 0 | 0 |
| `lake env lean -M 30000 /private/tmp/sc-tune-control-axioms.lean` | 1 | 0 | 0 |
| `lake env lean -M 30000 STune/Audit.lean` | 1 | 0 | 0 |
| `lake env lean -M 30000 /private/tmp/sc-tune-control-audit.lean` | 1 | 0 | 0 |

[observed] Final `date -u`: `Thu Oct 29 09:02:35 UTC 2026`. Final local supplement and `git diff --check` passed; no staged files.
