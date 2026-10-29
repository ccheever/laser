# Safety lane report

[observed] **Closed:** `STune.Split.Safety.proof : STune.Split.SafetyRow`,
in [Proof.lean](Proof.lean). Import `STune.Split.Safety.Proof` to use it.
The theorem elaborated and kernel-checked at 2026-10-29 08:23:03 UTC.
An explicit subsequent axiom print reported exactly
`[propext, Classical.choice, Quot.sound]`.

[observed] The assigned work is complete. No counterexample, admission, added
axiom, or `native_decide` was used. No other tuned row directory is imported.
No tracked source outside this directory changed; nothing was staged or
committed. The frozen `Rows.lean` SHA-256 remains
`af15bbb2537a0b4f797517efb66e9761bc4f50efa984d2bcfb44be41a7c88a65`.
`All.lean`, `Assembly.lean`, and all other packages remain untouched.

[observed] Six untracked helpers survived the interrupted session:
`Access.lean`, `Guards.lean`, `Local.lean`, `Meaning.lean`, `Replay.lean`, and
`Source.lean`. All were read and rebuilt. Repairs and extensions to the
surviving work are included here, alongside 128 additional Lean modules and
this report. The complete handoff comprises 134 Lean modules (8,079 lines);
the largest is `Complete.lean`, 599 lines. All 134 belong to the checked
`Proof.lean` import closure.

[inferred] The proof uses the closed clean-layer antecedent and contextual
traversal, identifies its actual clean path with this run by returning-path
uniqueness, and independently simulates the frozen tuned projection. The
local invariant interprets demanded scalar expressions, initialized-byte
ghosts, caller/pool bytes, demanded private data words, and mapped return
origins. Exact numeric addresses transport the actual source permission,
no-wrap and initialized-byte evidence even when registers or address modes
change. Calls follow their actual callee path. Saved-link payloads use the
composed code-origin map. The local dispatcher and graph induction discharge
the universal safety row without assuming another tuned row.

[inferred] Implementation decisions beyond the brief's fixed interface:

- Reuse the proved promoted-to-clean contextual traversal and its universally
  admitted source placements. The two-placement argument classifies ordinary
  reads; the existing pool argument handles literal reads.
- Recompute local demands over 901 return-matched blocks and 8,625 contextual
  rows. Exclude x30 and saved-link words from ordinary equality and maintain
  their origins separately. Check operands and carry obligations directly.
- Alpha-rename fresh load symbols to original promoted indices; check their
  freshness before extending a valuation.
- Use membership union (`eraseDups`) in the checker so kernel reduction does
  not depend on runtime sorting. Keep the original sorted proposal snapshot.
- Compare the entire identical 312-byte pool tail, including padding. This
  supplies byte equality; access permission still comes from the actual safe
  source access and introduces no fresh target pool bound.
- Check Boolean guard normalization locally, including the AL/NV inversion
  restriction. Split the finite kernel certificates across 85 modules to
  keep compilation small. Supply explicit graph successor coordinates to
  avoid expensive inference through tables.

[observed] Verification commands and outcomes (all Lake invocations retained
`LAKE_JOBS=1 LEAN_NUM_THREADS=1`):

| Command | Result |
| --- | --- |
| Serial `lake env lean -M 30000 -o <olean> <source>` over the local import closure, driven by `/tmp/sc-tune-safety-build-all.py` | PASS; all 134 modules checked/current; 800 finite chunk certificates cover demands, forms, replay, operand/carry support and pointer kinds |
| `lake --no-build build` | PASS; all 8,200 jobs current; preflight before the required build |
| `lake build` | PASS; 8,200 jobs; final log `/tmp/sc-tune-safety-lake-build.log` |
| `lake env lean -M 30000 STune/Split/Safety/Proof.lean` | PASS; prints exactly the three standard axioms; `/tmp/sc-tune-safety-final-axioms.log` |
| `lake env lean -M 30000 STune/Audit.lean` | PASS; 1,506 owned declarations, 1,196 theorems, 182 sources, zero admissions or added axioms, no execution overrides |
| `lake env lean -M 30000 /tmp/sc-tune-safety-owned-audit.lean` | PASS; the same audit body with this proof imported and its dependency closure selected: 4,205 owned declarations, 3,488 theorems, 182 sources, 61,839 reachable declarations, zero admissions or added axioms, no execution overrides |
| `npm run check` | PASS; seven budget categories, 22/22 regression tests, issue format, 129 LLP documents and 7,257 references; zero errors or unchecked references |
| `git diff --check` | PASS |
| Direct new-source line/whitespace check | PASS; maximum 599 lines; zero trailing-whitespace lines |

[observed] The frozen package audit's printed statement that four rows remain
is hard-coded in its unchanged source. Its imported package entry point does
not include this new module. The additional temporary audit above imports
`Safety.Proof` and audits its declarations and execution dependency closure.
No package audit source was edited.

[observed] The repository checks inspect tracked files, so they do not yet
include these unstaged sources. The orchestrator must rerun them after adding
the lane. `REPORT.md` exists on disk but is ignored by the existing shared
`.git/info/exclude` rule `REPORT.md`; no ignore configuration was changed.

[observed] Wall-clock milestones, all on 2026-10-29 UTC. Build completion
instants come from the serial build logs; the observation column records
actual `date -u` readings where taken.

| Milestone | Completion / observation | Time from start |
| --- | --- | --- |
| Resumption start (`date -u`) | 06:29:27 | 0 |
| First kernel demand chunk (`date -u`) | 06:36:59 | 7m32s |
| Six surviving helpers rebuilt (`date -u`) | 06:41:29 | 12m02s |
| All 135 demand chunks | 07:00:51 | 31m24s |
| All typed-form certificates | 07:05:17; observed 07:06:00 | 35m50s |
| All 901 replay blocks, certificate lookup and initial heap | 07:51:44; observed 07:54:01 | 1h22m17s |
| All direct operand/carry certificates | 07:57:50 | 1h28m23s |
| All pointer-kind certificates | 08:11:26 | 1h41m59s |
| Graph proof | 08:21:30 | 1h52m03s |
| Trace, dispatcher and universal theorem | 08:23:03; observed 08:23:06 | 1h53m36s |
| Required package build | 08:23:49; observed 08:23:56 | 1h54m22s |
| Explicit axiom print | 08:23:58 | 1h54m31s |
| Package and proof-imported audits | 08:24:47 / 08:25:13; observed 08:25:25 | 1h55m20s / 1h55m46s |
| Repository and whitespace checks (`date -u`) | 08:25:50 | 1h56m23s |

[observed] All proof compilation was serial with Lean's `-M 30000` limit.
The monitored semantic-build peak was 3.75 GB RSS; no memory stop was needed.
One process-rule deviation occurred during final verification: the package
and proof-imported audits overlapped for approximately five seconds
(08:24:42–08:24:47). Both finished successfully. No Lean process remains
running for this lane. No subprocess was launched to delegate proof work.

[inferred] Remaining estimate: **zero proof work** for this row. Integration
of its import into the orchestrator's assembly is outside this lane's edit
fence. No open mathematical obstacle remains for `SafetyRow`.

[observed] Complete file manifest. The finite certificate families are
`DemandFacts00.lean`–`DemandFacts16.lean`,
`FormsFacts00.lean`–`FormsFacts17.lean`,
`ReplayFacts00.lean`–`ReplayFacts14.lean`,
`LiveFacts00.lean`–`LiveFacts16.lean`, and
`OriginFacts00.lean`–`OriginFacts17.lean` (85 modules).
The other 49 modules are:

- `ADR.lean`
- `Access.lean`
- `Boundary.lean`
- `Complete.lean`
- `ControlAlgebra.lean`
- `ControlFacts.lean`
- `ControlMeaning.lean`
- `ControlPC.lean`
- `ControlRows.lean`
- `Demand.lean`
- `DispatchFacts.lean`
- `Dispatcher.lean`
- `Entry.lean`
- `Equality.lean`
- `Facts.lean`
- `Forms.lean`
- `Graph.lean`
- `GuardMeaning.lean`
- `Guards.lean`
- `Heap.lean`
- `HeapStores.lean`
- `Invariant.lean`
- `Live.lean`
- `LiveComplete.lean`
- `LoadRows.lean`
- `Local.lean`
- `Meaning.lean`
- `MemoryCheck.lean`
- `MemoryFacts.lean`
- `MemoryLoads.lean`
- `MemoryOrigins.lean`
- `Operands.lean`
- `OriginComplete.lean`
- `OriginKinds.lean`
- `Origins.lean`
- `Plain.lean`
- `Projection.lean`
- `Proof.lean`
- `ReadProvenance.lean`
- `ReadValues.lean`
- `Replay.lean`
- `Source.lean`
- `StoreHeap.lean`
- `StoreProvenance.lean`
- `StoreRows.lean`
- `StoreSupport.lean`
- `Table.lean`
- `Trace.lean`
- `ValueSteps.lean`

[observed] `REPORT.md` is the additional prose file in this directory.

[observed] End (`date -u`): **2026-10-29 08:28:18 UTC**. Total resumption wall time: **1:58:51**. The theorem closed within the seven-hour box.
