# Shaped values row

[observed] The closed theorem is [Proof.lean](Proof.lean):

```lean
theorem SShape.Split.Values.proof : SShape.Split.ValuesRow
```

[observed] The theorem proves final x0–x2 equality, final x19–x28 equality,
and restoration of the actual target entry x30 for every frozen `SShape.Run`.
It has no remaining proof premises. The final axiom command prints exactly
`[propext, Classical.choice, Quot.sound]`; see
`validator-shape/raw/values/final-axioms.log`.

[observed] Every source change is inside `SShape/Split/Values/`. Existing
tracked files, other packages, frozen IR, Rows and Assembly were unchanged.
The frozen Rows SHA-256 remains
`e38833587d194706980299719fb4660667b017a0d4187e7f14b04bde6e7fdb51`.
No other `SShape.Split.<Row>` proof directory is imported. Nothing was staged
or committed. Logs and generated proposals are ignored files under
`validator-shape/raw/values/`.

## Proof and implementation choices

[inferred] The following choices refine the orchestrator's brief; they are
not human ratifications of language or backend design:

- Use a hardware demand relation with actual BL-to-callee and RET-to-caller
  edges. BL defines x30; the induction executes the callee's real instructions.
  Checked incoming demands include the implicit flag reads of selects.
- Exclude x30 from ordinary live equality. A separate bounded code-origin
  relation tracks LR and the private saved-link slots, including the host tag.
  Ordinary read bytes and initialized ghosts agree on the source read domain.
- Transfer the proved tuned source's read and return monitor by deterministic
  returning-path uniqueness. Imported STune/SClean proofs concern those source
  facts; no shaped correctness row is assumed.
- Prove each pure macro for all 64-bit inputs. Nine ordered classes select
  literal source CFG paths; 36 source summaries execute the real instructions.
  The target arithmetic predicates agree at the live boundary, allowing x17
  and other dead scratch state to differ. The letter-fold identity uses a
  finite 256-case check plus an algebraic proof outside that range.
- Abstract intermediate states in separate named auxiliary theorems. Earlier
  nested execution proofs expanded too much in the kernel. The final summaries
  use single-step field equations and short literal data instead.
- Split the newline scan into guard exit, newline exit, and continuation.
  Their source lengths are 5, 12, and 15 instructions; target lengths are 2,
  6, and 8. The guard exit passes through source instruction 87. The two actual
  load footprints come from the arbitrary source trace, and memory equality
  identifies the byte before choosing the target path.
- Compose nonempty chunks by strong induction on the actual source trace
  length. Ordinary instructions advance the same live relation. The final
  return proves the public registers and actual host LR directly; no separate
  use of `run.abi` is needed for these scalar obligations.

[observed] The values audit checks 2,435 owned declarations and 1,972 theorems:
zero admissions, no added axioms, and no execution overrides in the 67,116
reachable declarations of the headline proof. The fresh frozen package audit
checks its 1,194 declarations and 947 theorems, scans all 163 Lean source files,
and audits the conditional assembly's 69,852-declaration closure.

## Milestones and time

[observed] UTC checkpoints were read with `date -u`. The first tool timestamp
was 20:11:01; `raw/values/start.txt` was initialized later at 20:14:04. The
checkpoint file is `raw/values/milestones.txt`. All dates below are 2026-10-29.

| Milestone | UTC checkpoint | Since previous checkpoint | Since start |
|---|---|---|---|
| Start: governing context and predecessor proofs | 20:11:01 | — | 0:00:00 |
| M1: all hardware-demand and old-monitor finite checks | 20:26:36 | 0:15:35 | 0:15:35 |
| M2: source monitor and initial-state helpers | 20:37:19 | 0:10:43 | 0:26:18 |
| M3: separate named-state source-path method works | 21:28:03 | 0:50:44 | 1:17:02 |
| M4: all 36 source cases verified | 21:44:28 | 0:16:25 | 1:33:27 |
| M5: source summary and finite interfaces | 21:46:48 | 0:02:20 | 1:35:47 |
| M6: macro, ordinary-value and complete scan adapters | 21:56:22 | 0:09:34 | 1:45:21 |
| M7: whole-trace theorem and frozen values row closed | 21:59:44 | 0:03:22 | 1:48:43 |
| M8: required package and values audits passed | 22:02:56 | 0:03:12 | 1:51:55 |

[observed] The proof build completed at 21:59:29 according to the log's file
mtime; 21:59:44 is the subsequent explicit UTC checkpoint. All final checks
are listed below. The seven-hour box ends at 03:11:01 UTC on 2026-10-30, before
the brief's absolute 03:35 deadline. Work stopped early because the theorem
closed, as allowed by the brief.

## Memory and unsuccessful formulations

[observed] Every Lean/Lake invocation used the prescribed 32 GB guard, with
one guarded command at a time and single-job/single-thread settings. There
were no guard memory stops, no raised limits, no `lake clean`, and no deletion
of `.lake`.

[observed] The heaviest attempted module was the temporary `Probe.lean`
(removed). A broad symbolic/nested-execution attempt had a largest recorded
RSS sample of **23.503 GB** before interruption; that interrupted guard did
not emit a final peak report, so this is a sampled maximum, not a claim of a
complete peak measurement. A separate failed formulation reported 15.14 GB.
The final named-state method replaced those attempts. Interrupted-process
notes are preserved in `raw/values/interrupted-probe.txt` and
`raw/values/source-cases-interrupt.json`.

[observed] The largest completed final verification process reported
**3.93 GB** in both audit commands. The closed headline build reported
**2.90 GB**. A development batch reported 5.46 GB while rejecting an unfinished
scan formulation. Failed development commands did not provide any premises
for the closed theorem; its final closure and all 1,972 values theorems were
audited without admissions.

## Verification

[observed] All commands in this table ran through
`/Users/ccheever/projects/laser-lanes/_orch/lean-guard.py <log> ...`.
Lean commands ran in `validator-shape`; npm and git ran at the repository root.

| Command | Result | Guard wall time / peak RSS | Log under `raw/values/` |
|---|---|---|---|
| `lake build SShape.Split.Values.Proof` | PASS, 8,698 Lake jobs; exact standard axioms | 3.9 s / 2.90 GB | `proof-2.log` |
| `lake build` | PASS, 8,572 jobs; default package audit target | 2.1 s / 0.19 GB | `final-build.log` |
| `lake env lean -M 30000 SShape/Split/Values/Axioms.lean` | PASS, exact headline axioms plus values audit | 32.3 s / 3.93 GB | `final-axioms.log` |
| `lake env lean -M 30000 SShape/Audit.lean` | PASS, fresh package audit including all 163 source files | 32.9 s / 3.93 GB | `final-package-audit.log` |
| `npm run check` | PASS, 7 budget categories, 22/22 cap regressions, issues, 130 LLP docs, 7,759 refs, zero errors/unchecked refs | 4.7 s / 0.06 GB | `final-npm-check.log` |
| `git diff --check` | PASS | 0.2 s / 0.01 GB | `final-diff-check.log` |

[observed] Development checks also ran guarded `lake build` on all
`Checks.G00`–`G08`, `Checks.O00`–`O11`, the 36 `SourceCases.Bnm` modules,
and the scalar, link, monitor, machine, memory, control, macro and scan helpers.
The final Proof dependency graph contains all 136 non-audit lane modules.
Intermediate failures and interrupted exploratory checks remain in the
`raw/values/` log files; the successful final transitive build supersedes them.

[observed] npm and git inspect tracked files, and the lane was explicitly
forbidden to stage its new files. A separate scan of all new Lean sources
found no trailing whitespace or tabs, no prohibited proof admissions,
no other shaped-row proof imports, and no file over the 1,500-line limit.
The maximum is 596 lines (`SourceCases/B38.lean`). The orchestrator should
rerun the repository check after adding the files.

## Reproduction and handoff

[observed] `Demand.lean` quotes the untrusted ignored file
`raw/values/demand.json`. To recreate that file from the package's existing
shape/tune raw inputs before a fresh build, run:

```sh
python3 SShape/Split/Values/propose.py
```

[observed] The source/scan proof generators are optional: their generated Lean
modules are included in the handoff. `source_cases.py` additionally reads the
ignored local path proposal `raw/values/paths.json` when regenerating those
source files. Normal compilation of the included source files does not need
that path JSON. All proposed data consumed by the proof is checked by Lean.

[observed] The shared Git info/exclude contains a `REPORT.md` rule. This report exists on disk but is ignored; the orchestrator must explicitly force-add it if it should be committed. The lane did not change that exclusion or stage any file.

[inferred] Remaining proof-work estimate: **zero**. There are no open proof
obligations or requested statement changes. Integration, staging and committing
belong to the orchestrator. No official benchmark was run or claimed.

## Created-file manifest

[observed] The handoff contains 137 Lean modules, three Python proposal/proof
generators and this report, all under `validator-shape/SShape/Split/Values/`.
Existing files changed: none. The exact files are grouped below.

[observed] `./`: `ADRRows.lean`, `Asm.lean`, `Axioms.lean`, `Checks.lean`, `Chunks.lean`, `Classes.lean`, `ControlBase.lean`, `ControlMore.lean`, `ControlValues.lean`, `Coordinates.lean`, `Demand.lean`, `Fields.lean`, `LinkRows.lean`, `Links.lean`, `LocalFacts.lean`, `Machine.lean`, `MachineAfter.lean`, `MacroClass.lean`, `MacroFacts.lean`, `MacroInfo.lean`, `MacroPaths.lean`, `MacroStatic.lean`, `MacroStep.lean`, `MacroTarget.lean`, `MemoryFacts.lean`, `MemoryRows.lean`, `PinsFacts.lean`, `Predicates.lean`, `Prefix.lean`, `ProjectionAsm.lean`, `Proof.lean`, `Pure.lean`, `Registers.lean`, `RegularControl.lean`, `RegularStep.lean`, `RegularValues.lean`, `Relatives.lean`, `Scalar.lean`, `ScalarRows.lean`, `SiteFacts.lean`, `SmallPins.lean`, `SourceCode.lean`, `SourcePlans.lean`, `SourceSummary.lean`, `TargetSummary.lean`, `Trace.lean`, `TunedMonitor.lean`, `propose.py`, `scan_cases.py`, `source_cases.py`.

[observed] `Checks/`: `G00.lean`, `G01.lean`, `G02.lean`, `G03.lean`, `G04.lean`, `G05.lean`, `G06.lean`, `G07.lean`, `G08.lean`, `M0.lean`, `M1.lean`, `M2.lean`, `M3.lean`, `O00.lean`, `O01.lean`, `O02.lean`, `O03.lean`, `O04.lean`, `O05.lean`, `O06.lean`, `O07.lean`, `O08.lean`, `O09.lean`, `O10.lean`, `O11.lean`, `S0.lean`, `S1.lean`, `S2.lean`, `S3.lean`, `S4.lean`, `S5.lean`, `S6.lean`, `S7.lean`, `S8.lean`.

[observed] `SourceCases/`: `B00.lean`, `B01.lean`, `B02.lean`, `B03.lean`, `B04.lean`, `B05.lean`, `B06.lean`, `B07.lean`, `B08.lean`, `B10.lean`, `B11.lean`, `B12.lean`, `B13.lean`, `B14.lean`, `B15.lean`, `B16.lean`, `B17.lean`, `B18.lean`, `B20.lean`, `B21.lean`, `B22.lean`, `B23.lean`, `B24.lean`, `B25.lean`, `B26.lean`, `B27.lean`, `B28.lean`, `B30.lean`, `B31.lean`, `B32.lean`, `B33.lean`, `B34.lean`, `B35.lean`, `B36.lean`, `B37.lean`, `B38.lean`, `G0.lean`, `G1.lean`, `G2.lean`, `G3.lean`.

[observed] `Scan/`: `Asm.lean`, `Code.lean`, `Facts.lean`, `Memory.lean`, `ReadPair.lean`, `SourceEnter.lean`, `SourceMore.lean`, `SourceOutside.lean`, `SourceProbe.lean`, `SourceStop.lean`, `Static.lean`, `Step.lean`, `Summaries.lean`, `TargetMore.lean`, `TargetOutside.lean`, `TargetStop.lean`.

[observed] End: **2026-10-29 22:06:06 UTC**. Total lane wall time: **1:55:05**. All required checks passed; remaining estimate is zero.
