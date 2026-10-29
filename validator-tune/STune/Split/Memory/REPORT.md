# Lane sc-tune-memory report

[observed] **Complete.** `Proof.lean` closes exactly:

```lean
theorem STune.Split.Memory.proof : STune.Split.MemoryRow
```

[observed] Its independently printed axiom closure is exactly
`[propext, Classical.choice, Quot.sound]` (`Axioms.lean`, verified at
10:03:20 UTC). The row compares every token byte and all 240 refusal bytes,
including initialized ghosts and untouched tails. There is no remaining
premise, admission, added axiom, or execution override in this proof.

[observed] All source changes are inside
`validator-tune/STune/Split/Memory/`. No staging or commit was performed.
The six frozen SHA-256 pins in `SPLIT.md` all match, including the row,
assembly, run, endpoint, tuned binary and original certificate. The final
66-module source/output receipt has zero hash mismatches.

[inferred] The independent joint invariant retains ordinary bytes outside
saved-link slots, plus the 309 pool bytes. Real read equality justifies each
shared symbolic load name. Saved links carry a separate numerical code map
and actual call origin. Source safety establishes initialized link restores;
the earlier cleanup proof supplies actual ordinary read provenance and the
pool bound. Interpreted scalar values and actual branch choices carry the
memory invariant through the admitted instruction list and frozen projection.
No other tune row directory is imported.

[observed] The final build recompiled **66/66** imported local proof modules
in dependency order from unchanged final sources. All **964/964** block
checks passed in **241** bounded kernel reductions. Source and output hashes,
module order and times are in `raw/final-build-receipt.json`. Full commands,
exit codes, timings, peak RSS and output logs are in
`raw/verification.jsonl` and its referenced logs.

[observed] Verification results (all Lake commands retain `LAKE_JOBS=1` and
`LEAN_NUM_THREADS=1`; all direct Lean checks use `-M 30000`):

| Command | Result |
| --- | --- |
| `lake env lean -D Elab.async=false -M 30000 -o ... STune/Split/Memory/<module>.lean`, once per final dependency | Pass, 66/66 modules; 964/964 blocks |
| `lake env lean -M 30000 STune/Split/Memory/Axioms.lean` | Pass; exactly the three standard axioms |
| `lake env lean -M 30000 STune/Split/Memory/Audit.lean` | Pass; 2,360 owned declarations, 2,034 theorems, 68 sources, 62,094 reachable declarations; zero admissions, added axioms or execution overrides |
| `lake env lean -M 30000 STune/Audit.lean` | Pass; 1,506 declarations, 1,196 theorems, 116 current sources, 61,775 reachable declarations; zero admissions, added axioms or execution overrides |
| `lake --no-build build` | Pass; confirmed the default build was warm before launching it |
| `lake build` in `validator-tune/` | Pass; 8,200 cached jobs replayed |
| `python3 validator-tune/STune/Split/Memory/scalar-demand.py` | Pass; regenerated the identical required proposal JSON |
| `npm run check` | Pass; 22/22 caps regressions, issue format passes; 129 LLP documents, 7,193 references, zero errors and zero unchecked |
| `git diff --check` | Pass |
| Lane-local whitespace, final-newline, line-cap, scope and source/output checks | Pass; 71 files, largest Lean file 314 lines, 66 source/output pairs, six frozen pins |

[observed] The frozen package defaults import the conditional assembly. The
row audit imports the new `Proof.lean` directly. The direct package audit was
executed again against all 116 actual sources; Lake's cached audit log is a
replay. The repository gate's tracked-file limitations still apply, so the
orchestrator should rerun it after staging these files.

[observed] Development failures were corrected before the accepted checks.
The audit helper initially needed explicit `Nat` types on two logging
counters; its corrected rerun passes. A monolithic graph reduction was stopped
around 31.5 GB and replaced by bounded checks. An early brief diagnostic
overlap followed a denied cross-session signal; the diagnostic was stopped
through its exec session. All final jobs were serialized. Unused exploratory
helpers are archived as text under ignored `raw/exploration/`.

[inferred] Decisions beyond the brief: use the stronger retained-byte domain;
track actual call origins; conservatively include all 21 call continuations
at returns; interpret all ordinary scalar locations locally; canonicalize
CSET inversion using a proved condition identity; materialize snapshots as
arrays; split reductions into small groups; rebuild the full final dependency
chain to remove stale incremental imports. These choices strengthen or
organize the proof without changing its frozen statement.

[observed] Milestones, all **2026-10-29 UTC**, recorded with `date -u`:

| Milestone | UTC | Time since previous milestone |
| --- | --- | --- |
| Resumption start | 06:50:46 | — |
| Local semantic foundation | 07:55:35 | 64m 49s |
| Joint local rules compile | 09:01:09 | 65m 34s |
| Actual-trace induction compiles | 09:03:48 | 2m 39s |
| Final dependency rebuild starts | 09:18:54 | 15m 06s |
| M1: all finite checks and local rules closed | 10:03:17 | 44m 23s |
| M2: requested headline closed | 10:03:18 | 1s |
| M3: required verification and scope checks pass | 10:05:43 | 2m 25s |
| Final report / end | 10:06:50 | 67s |

[observed] Total resumption wall clock: **3:16:04**. Final fresh build: **44m 24s**.
Largest successful final owned-process RSS: **13.57 GB**. No process
reached 40 GB. End timestamp: **2026-10-29 10:06:50 UTC**.

[inferred] Remaining work in this lane: **none**; remaining estimate **0**.
There is no open proof obstacle. Orchestrator integration and commit remain
with the orchestrator under the brief.

[observed] Rebuild input: ignored `raw/scalar-demand-all.json`, regenerated by
`scalar-demand.py` from the existing frozen `validator-tune/raw/tune/`
evidence. Its SHA-256 is
`9f074f346c5a01eefe94715eb08b81b13696f9b089e9b3c5fb09176cd915963f`.
`README.md` gives the regeneration command. This `REPORT.md` is ignored by the
repository's local exclude rule; preserve it explicitly at handoff. No files
were staged to bypass that rule.

[observed] Files delivered: `README.md` updated; the following **68 Lean
modules**, `scalar-demand.py`, and this `REPORT.md` are new lane files relative
to git. Generated proposal data, logs, receipts and exploratory archives stay
under ignored `raw/`. Complete Lean source inventory:

- `ADR.lean`, `Access.lean`, `Audit.lean`, `Axioms.lean`, `Blocks.lean`, `Boolean.lean`.
- `Boundary.lean`, `Bytes.lean`, `Checked.lean`, `Classification.lean`, `ControlCases.lean`, `ControlData.lean`.
- `ControlPC.lean`, `ControlShape.lean`, `Cursor.lean`, `Edges.lean`, `Equality.lean`, `FiniteFacts.lean`.
- `FiniteG00.lean`, `FiniteG01.lean`, `FiniteG02.lean`, `FiniteG03.lean`, `FiniteG04.lean`, `FiniteG05.lean`.
- `FiniteG06.lean`, `FiniteG07.lean`, `FiniteG08.lean`, `FiniteG09.lean`, `FiniteG10.lean`, `FiniteG11.lean`.
- `FiniteG12.lean`, `FiniteG13.lean`, `FiniteG14.lean`, `FiniteG15.lean`, `Footprints.lean`, `Frames.lean`.
- `GuardSound.lean`, `Identity.lean`, `Initial.lean`, `Internal.lean`, `InternalChecks.lean`, `Interpretation.lean`.
- `LinkMemory.lean`, `Links.lean`, `Loads.lean`, `Machine.lean`, `MemoryCases.lean`, `MemoryStep.lean`.
- `Metadata.lean`, `MetadataSound.lean`, `PC.lean`, `Path.lean`, `Precedent.lean`, `Proof.lean`.
- `ScalarMeaning.lean`, `ScalarReplay.lean`, `ScalarStep.lean`, `Semantic.lean`, `SourceAccess.lean`, `SourceFacts.lean`.
- `SourceTrace.lean`, `State.lean`, `Steps.lean`, `SymbolicMemory.lean`, `TargetChecks.lean`, `Targets.lean`.
- `TraceBasics.lean`, `Words.lean`.
