# Tuned values row

[observed] The closed theorem is in `Proof.lean`:

```lean
theorem STune.Split.Values.proof : STune.Split.ValuesRow
```

[observed] `lake env lean -M 30000 STune/Split/Values/Axioms.lean` prints exactly
`[propext, Classical.choice, Quot.sound]`. The theorem proves actual final
x0–x2 equality, actual final x19–x28 equality, and restoration of the target's
entry x30 for every frozen `STune.Run`. There are no remaining proof premises.

[observed] All source and helper changes are under `STune/Split/Values/`.
`Rows.lean` remains SHA-256
`af15bbb2537a0b4f797517efb66e9761bc4f50efa984d2bcfb44be41a7c88a65`.
The frozen assembly, existing STune modules, other packages and IR are
unchanged. No other STune row directory is imported. Nothing was staged or
committed.

## Milestones and time

[observed] The current capacity-error resumption began with `date -u` at
**2026-10-29 06:56:26 UTC**. Preserved helpers and logs were read first. The
previous process lock was removed only after both recorded PIDs were absent.
Earlier-session records remain in `raw/commands.jsonl`; the table measures
only this resumption. UTC checkpoints were recorded with `date -u` and the
supervisor's command start/completion timestamps.

| Milestone | UTC | Elapsed from start | Result |
|---|---|---|---|
| Start | 06:56:26 | 0:00:00 | Read preserved work and governing context |
| M1 | 07:20:42 | 0:24:16 | Restored helper meanings and initial 61 replay chunks |
| M2 | 07:29:40 | 0:33:14 | Actual clean-source read and return monitors closed |
| M3 | 08:11:23 | 1:14:57 | Actual recipe value interpretation `local_row` closed |
| Strengthened certificates | 08:25:46 | 1:29:20 | All 61 final replay chunks kernel-checked |
| M4 | 08:40:50 | 1:44:24 | Full values theorem closed; standard axioms only |
| Initial required checks | 08:44:15 | 1:47:49 | Package build, both audits, headline axioms and npm passed |
| M5: serial rebuild | 09:03:48 | 2:07:22 | 65/65 lane module builds passed; no memory or concurrency stop |
| M6 / end | 09:05:18 | 2:08:52 | Fresh headline axioms and package audit passed; final report complete |

[inferred] The remaining estimate for proof work is **zero**. The serial Lake
build of every lane module passed, validating package dependency traces as
well as direct Lean elaboration. The absolute deadline is 14:00 UTC;
the seven-hour box from this resumption ends at 13:56:26 UTC.

## Proof and implementation choices

[inferred] The actual source trace drives the simulation. A cursor carries a
checked block prefix, scalar meanings under distinct source/target entry
valuations, demanded boundary equalities, byte and initialized-ghost equality
on the read domain, and paired saved-link origins. It advances through real
recipes and restarts the next block from checked incoming claims.

[observed] Source reads and returns are supplied by proved monitors over the
same arbitrary `STune.Run`. These transfer the earlier clean lane's actual
cleanup cursor and return origins through deterministic returning-path
uniqueness. Read provenance reuses its two-disjoint-placement argument; pool
reads use the actual guarded index bound. The source monitor checks 8,985
original sites in 141 chunks and the actual function return continuations.

[inferred] These local choices were not fixed by the brief:

- Exclude physical LR from ordinary scalar meanings and track it with bounded
  source/target origin pairs, including stored link slots and the host tag.
- Carry separate source and target dead-register valuations at block entry;
  share only demanded ordinary values, SP and checked Boolean relations.
- Strengthen the lane's finite replay obligations with exact actual successor
  edges, branch families, relocated offsets, alignment, guard safety,
  incoming-claim safety and LR memory parity. The frozen checker is unchanged.
- Prove structural `ReflBEq` and `LawfulBEq` instances locally for existing
  expression syntax, so successful equality tests become propositional facts.
- Use constructor equations for the overlapping recipe matcher instead of
  broadly unfolding its cases. Keep expensive finite checks in leaf modules.
- Split the 964 block checks into 61 chunks in eight modules, and the 8,985
  source-site checks into 141 chunks in four modules, to bound memory.
- Prove local mapped control transport inside this lane to compose values;
  reuse no theorem from another tuned row directory.
- Add scoped headline/environment audit entry points because the frozen
  package audit's import closure does not include the new lane.
- Use the local `run.py` supervisor for serial commands, UTC/RSS records,
  a 38 GB stop, and a stop if an owned command starts two Lean processes.

[observed] `demand.py` proposes the ignored `raw/demand.json` input from existing
package raw inputs; `Demand.lean` snapshots it as data. Kernel-checked replay
and flow obligations justify its uses. Generation is documented in README.
This generated data is not a trusted proof result.

## Verification

[observed] Commands run from the repository root through `run.py` execute in
`validator-tune`, with `LAKE_JOBS=1` and `LEAN_NUM_THREADS=1`. Direct proof
commands use `-M 30000`. The successful checks before the complete serial rebuild were:

| Command | Result |
|---|---|
| `python3 validator-tune/STune/Split/Values/run.py build` | PASS; 8,200 jobs, warm cache; 4.57 s |
| `python3 validator-tune/STune/Split/Values/run.py env lean -M 30000 STune/Split/Values/Axioms.lean` | PASS; exactly the three standard axioms |
| `python3 validator-tune/STune/Split/Values/run.py env lean -M 30000 STune/Audit.lean` | PASS; 1,506 owned declarations / 1,196 theorems; 114 source files scanned; zero admissions or added axioms; 61,775 reachable declarations; no execution overrides |
| `python3 validator-tune/STune/Split/Values/run.py env lean -M 30000 -o .lake/build/lib/lean/STune/Split/Values/Audit.olean STune/Split/Values/Audit.lean` | PASS; environment including this lane: 2,954 owned declarations / 2,277 theorems; zero admissions or added axioms; 60,794 reachable declarations; no execution overrides |
| `npm run check` | PASS initially in 6.29 s, and after the final tracked edit in 4.87 s; 22/22 caps regression tests, issue format, 129 LLP docs / 7,190 refs, zero errors or unchecked refs |
| `git diff --check` | PASS; no whitespace errors |
| `python3 validator-tune/STune/Split/Values/demand.py` | PASS; four iterations per side; 74,976 source and 74,644 target live entries; regenerated SHA-256 unchanged: `6b7f24c09ca5a984b9758648a4b5660ff42db2c378d25497e5e0d11fdbd12afe` |

[observed] The frozen package audit still prints that four universal rows
remain: that is its existing assembly-status message, and its import closure
does not inspect `Values.proof`. The explicit lane audit above imports and
checks that theorem. The default package build also does not include the lane;
every lane module is separately built below.

[observed] The repo gate inspects tracked files. New Lean modules remain
untracked because the brief prohibits staging; the orchestrator must rerun
`npm run check` after adding them. `REPORT.md` is also ignored by the shared
repository's `.git/info/exclude`; it exists here but requires deliberate
inclusion by the orchestrator. Raw proposals and command logs are ignored.

## Files

[observed] `README.md` is the only pre-existing tracked file changed, to record
the closed result and rebuild instructions. New sources are 65 Lean modules
(4,891 lines; the largest is 206 lines, below the 1,500-line cap), plus
`demand.py`, `run.py` and this report. The ignored `raw/Probe.lean` is an
intermediate diagnostic and is not a deliverable. Detailed commands, failures
while developing helpers, elapsed times and peak RSS are in the local
`raw/commands.jsonl`; a failed command is not counted as a proof result.

[observed] Module groups:

- Inputs and finite checking: Demand, Check, ReplayChecks, Checks/G00–G07,
  Certificates, SourceFacts, SourceChecks/G00–G03, SourceCertified, RootExits.
- Machine interpretation: Scalar, Replay, Stability, State, Guards,
  Assignments, Links, Memory, Entry, Boundary, Machine, Fields, MemoryForms,
  MemoryRows, LinkRows, ScalarRows, ControlRows, ADRRows, Equality,
  StepEquations, MemoryCheckSound, SiteFacts, ConditionalRows, Local.
- Actual source monitors: SourceReads, SourceMonitor, SourceTrace,
  SourceReturns, ReturnTrace.
- Composition and conclusion: Prefixes, Coordinates, MachineAfter, FlowFacts,
  PCAlgebra, PCTransport, ReturnPC, BlockShape, Certified, Cursor,
  BoundaryFacts, Advance, Terminal, Trace, Proof, Axioms, Audit.

[inferred] No open mathematical obstacle remains. Integration of the four
rows and any official performance measurement belong to the orchestrator.

## Serial build command manifest

[observed] The serial check runs the following command once for each of the
65 module suffixes below, in this dependency order:

```sh
python3 validator-tune/STune/Split/Values/run.py build STune.Split.Values.<suffix>:olean
```

```text
Demand
Check
Scalar
Replay
Stability
State
Assignments
Links
Memory
SourceReads
SourceFacts
SourceChecks.G00
SourceChecks.G01
SourceChecks.G02
SourceChecks.G03
SourceCertified
SourceMonitor
SourceTrace
SourceReturns
ReturnTrace
Guards
Entry
Machine
Fields
ADRRows
ReplayChecks
Checks.G00
Checks.G01
Checks.G02
Checks.G03
Checks.G04
Checks.G05
Checks.G06
Checks.G07
Certificates
Prefixes
BlockShape
Certified
FlowFacts
Coordinates
RootExits
PCAlgebra
ScalarRows
SiteFacts
MemoryForms
MemoryRows
LinkRows
ControlRows
StepEquations
ConditionalRows
Equality
MemoryCheckSound
Local
PCTransport
ReturnPC
MachineAfter
Cursor
Boundary
BoundaryFacts
Advance
Terminal
Trace
Proof
Audit
Axioms
```

[observed] All **65/65** serial module build commands passed, from
2026-10-29 08:44:23 UTC to 09:03:38 UTC (19 min 15 s). The completion
checkpoint was recorded by `date -u` at **09:03:48 UTC**. The serial run
peaked at **23.431 GB** RSS; no memory or concurrency stop occurred. The
whole resumption peaked at **23.442 GB**, below the 38 GB supervisor stop.
The rebuilt lane audit again reports 2,954 owned declarations, 2,277 theorems,
zero admissions, no added axioms and no execution overrides.

## Completion

[observed] Final rebuilt-headline check: `lake env lean -M 30000
STune/Split/Values/Axioms.lean` passed at 09:04:05 UTC, again with exactly
`propext`, `Classical.choice`, `Quot.sound`. The repeated package audit passed
at 09:04:35 UTC with the same zero-admission / standard-axiom / no-override
results. Final `git diff --check` passed, and a direct whitespace scan of all
69 deliverable files found zero violations.

[observed] The resumption command ledger contains 212 supervised Lake commands:
153 successful commands, 59 transient failed elaboration attempts during proof
development, and zero supervisor stops. All 65 final serial module commands
and every requested final verification command passed. Full command arguments
and outputs remain in the ignored local ledger/logs.

[observed] End (`date -u`): **2026-10-29 09:05:18 UTC**. Total wall clock from the latest
resumption: **2:08:52**. No Lean process remains from this lane.

[inferred] ValuesRow is complete; remaining estimate **0 hours** and no open
proof problem. The orchestrator owns staging (including the ignored report),
rerunning the tracked-file gate after staging, row integration and commits.
