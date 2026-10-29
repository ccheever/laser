# Safety row report

[observed] Work started at **2026-10-29 20:10:53 UTC**. This lane owns only
`validator-shape/SShape/Split/Safety/**`; no commits or staging were performed.
The frozen `Rows.lean` SHA-256 remains
`e38833587d194706980299719fb4660667b017a0d4187e7f14b04bde6e7fdb51`.

## Result

[observed] **Closed:** `SShape.Split.Safety.proof : SShape.Split.SafetyRow`
in `Proof.lean`. The first complete proof build passed at **21:18:55 UTC**,
68 minutes 2 seconds after start. Its printed axioms are exactly `propext`,
`Classical.choice`, and `Quot.sound` (`raw/safety-proof-first.log`).

[inferred] The proof independently simulates the actual frozen source-PC
projection. It reuses the proved tuned traversal to export source read domains
and saved-link protection, then proves actual shaped access safety. Its
interprocedural liveness follows real calls and overapproximates every saved
return by all call continuations. All 4,419 source words have checked effects,
forms, uses, carry edges, and fusion boundaries (70 small kernel checks).

[inferred] The four pure macros are interpreted on actual states. Nine
unsigned intervals cover arbitrary 64-bit inputs, including values above 255;
ASCII folding uses a kernel-checked 256-case lemma plus the wide-value bound.
No byte-origin premise is assumed. The newline proof handles bound exit,
newline exit and cursor advance. Its actual descriptor and byte loads transport
source addresses, read-byte agreement, permissions, no-wrap and initialization.
Saved links use a separate code-origin relation. A strong induction consumes
ordinary words or nonempty literal fusion prefixes from the actual returning
source trace. No other SShape row is imported.

## Milestones

[observed] UTC timestamps recorded with `date -u`:

| UTC, 2026-10-29 | Milestone | Time since previous milestone |
| --- | --- | --- |
| 20:10:53 | Start | — |
| 20:16:38 | Source adapter and monitored tuned traversal checked | 5m 45s |
| 20:21:21 | All 4,419 local liveness/effect checks closed | 4m 43s |
| 20:53:15 | First actual pure CFG path closed | 31m 54s |
| 21:05:30 | All four universal actual-state macro proofs closed | 12m 15s |
| 21:18:55 | Newline, trace induction and closed SafetyRow theorem checked | 13m 25s |
| 21:20:10 | Local axiom/override audit passed | 1m 15s |
| 21:21:43 | Fresh package audit passed, including all 78 source files | 1m 33s |
| 21:23:40 | Required checks and direct unstaged-file checks complete; end | 1m 57s |

## Memory and unsuccessful formulations

[observed] Every Lean/Lake invocation used the supplied 32 GB process-group
guard with its required serial environment; logs are under `validator-shape/raw/`.
No limit was raised, no build directory was removed, and no `lake clean` ran.
A discarded certificate-replay experiment peaked at **31.46 GB** and hit
Lean's kernel memory limit. An early deeply nested symbolic simplification
peaked at **23.47 GB** and failed simplifier/recursion limits. Neither result
contributes a declaration to the delivered proof. The retained formulation
uses small literal paths, per-region kernel checks and existing scalar lemmas.
The heaviest retained macro build peaked at **4.13 GB**
(`Macro03`, 60.7 seconds for that guarded build).

[observed] An exploratory default bit-vector decision tactic exposed a
nonstandard generated axiom; it was discarded. The delivered files contain no
such tactic, added axiom, admission, or native proof decision. All proof
certificates are checked by Lean's kernel. Temporary experimental modules were
removed from this lane; quotation producers now use the frozen typed source
and require no scratch JSON or external generator.

## Verification

[observed] All commands below ran through
`/Users/ccheever/projects/laser-lanes/_orch/lean-guard.py`, with logs in
`validator-shape/raw/`; Lean/Lake commands ran in `validator-shape`.

| Guarded command | Result | Guard time / peak GB | Log |
| --- | --- | --- | --- |
| `lake build SShape.Split.Safety.Proof` | PASS; all 8,613 jobs; headline uses exactly the three standard axioms | 143.5s / 4.13 | `safety-proof-first.log` |
| `lake build SShape.Split.Safety.Audit` | PASS; 2,153 owned declarations, 1,880 theorems, 0 admissions, no added axioms; 66,730 reachable declarations, no execution overrides | 34.8s / 4.13 | `safety-final-local-audit2.log` |
| `lake build` | PASS; 8,572 jobs, frozen package's default audit target | 2.1s / 0.19 | `safety-final-lake-build.log` |
| `lake env lean -M 30000 SShape/Split/Safety/Proof.lean` | PASS; `#print axioms SShape.Split.Safety.proof` prints exactly `propext`, `Classical.choice`, `Quot.sound` | 1.4s / 2.75 | `safety-final-axioms.log` |
| `lake env lean -M 30000 SShape/Audit.lean` | PASS; 1,194 owned declarations, 947 theorems, 0 admissions; 78 source files freshly scanned; 69,852 reachable declarations, no execution overrides | 29.7s / 3.93 | `safety-final-package-audit.log` |
| `npm run check` (repository root) | PASS; 7 budget categories, 22/22 caps regression tests, issue format; 130 LLP docs, 7,673 references in 11,597 tracked files, 0 errors/unchecked | 5.0s / 0.06 | `safety-final-npm.log` |
| `git diff --check` (repository root) | PASS; no tracked diff | 0.2s / 0.01 | `safety-final-diff.log` |
| Direct new-file whitespace, source-line-cap and scope checks using Python | PASS; 52 Lean sources / 53 files, largest source 913 lines; whitespace, prohibited proof constructs, references and row import scope | 0.1s / 0.00 | `safety-final-local-text.log` |

[observed] The first local audit build failed because two mutable counters
needed explicit `Nat` annotations; the corrected audit passed as above
(`safety-final-local-audit.log`, 4.1s / 2.81 GB).


## Decisions within this lane

[inferred] The brief did not dictate these implementation choices:

- Use an interprocedural live-register certificate over actual call edges,
  with conservative return edges, instead of transferring clobber summaries.
- Track saved return addresses separately from scalar live equality, retaining
  the existing public read domain and saved-link byte relation.
- Prove each classifier for all 64-bit inputs by nine numeric intervals,
  rather than establish byte origins at every classifier entry.
- Cut small literal prefixes out of arbitrary actual returning traces using
  instruction uniqueness, then induct on remaining source length.
- Generate only candidate data at elaboration; check every semantic pin in
  the kernel. Recompute liveness from typed instructions for a self-contained
  clean build.
- Add a local audit of this proof's owned declarations and complete dependency
  closure, since the frozen package audit imports the conditional assembly.

## Files

[observed] All created Lean files are in this directory:

- `ADRRow.lean`
- `Audit.lean`
- `BoundaryPins.lean`
- `Chunks.lean`
- `ControlAlgebra.lean`
- `ControlRows.lean`
- `ControlValues.lean`
- `Facts.lean`
- `Facts00.lean`
- `Facts01.lean`
- `Facts02.lean`
- `Facts03.lean`
- `Facts04.lean`
- `Facts05.lean`
- `Facts06.lean`
- `FactsSound.lean`
- `Frames.lean`
- `Local.lean`
- `Macro00.lean`
- `Macro00Sound.lean`
- `Macro01.lean`
- `Macro01Sound.lean`
- `Macro02.lean`
- `Macro02Sound.lean`
- `Macro03.lean`
- `Macro03Sound.lean`
- `MacroInterface.lean`
- `MemoryHeap.lean`
- `MemoryOperands.lean`
- `MemoryRow.lean`
- `MemoryValues.lean`
- `Monitor.lean`
- `NewlineChunk.lean`
- `NewlineData.lean`
- `NewlineEvidence.lean`
- `NewlineExec.lean`
- `NewlineLoads.lean`
- `NewlineValues.lean`
- `Normal.lean`
- `One.lean`
- `Ordinary.lean`
- `Predicates.lean`
- `Prefix.lean`
- `Proof.lean`
- `PureFrames.lean`
- `PureRow.lean`
- `ReadFrames.lean`
- `Regions.lean`
- `ScalarExec.lean`
- `Source.lean`
- `State.lean`
- `Trace.lean`

[observed] `REPORT.md` is the only additional prose artifact. Raw guarded logs
are ignored build diagnostics, as required by the brief.

[observed] The shared Git exclude file ignores `REPORT.md`; the orchestrator
must include this report explicitly when staging. No exclude rule was changed.
The clean-layer safety report was absent in this checkout; its available
safety proof modules and the tune-layer safety report supplied the precedent.

## Completion and remaining work

[observed] The requested row is complete. The exact theorem is closed, its
axioms were printed independently, both audits passed, and every required
repository check passed. No existing source or frozen statement was edited.
All 52 new Lean files and this report remain unstaged. `npm run check` and
`git diff --check` inspect tracked files, as the brief notes; the local audit
and direct new-file checks cover the unstaged proof sources. The orchestrator
must rerun repository checks after staging them.

[observed] End: **2026-10-29 21:23:40 UTC** (`date -u`); total wall time
**1h 12m 47s**. Final `git status --short` lists only the new safety directory;
`git diff --name-only` is empty and the frozen row hash still matches.

[inferred] Remaining estimate for this lane's proof: **0 lane-hours**. There
are no open proof obligations or blockers for `SafetyRow`. Integrating the
other three rows and committing belongs to the orchestrator.

## Exploratory guarded checks

[observed] The following earlier build/evaluation iterations were retained
in `raw/` for review. FAIL records an unsuccessful intermediate formulation,
not an obligation in the delivered theorem. Exact failing Lean compiler
invocations and diagnostics are in the corresponding logs. The diagnostic
inspection used direct Lean evaluation; the other entries were guarded Lake
builds of the affected local modules.

| Log under `raw/` | Outcome |
| --- | --- |
| `safety-bv-omega.log` | FAIL |
| `safety-facts-sound.log` | PASS |
| `safety-facts.log` | PASS |
| `safety-facts00.log` | PASS |
| `safety-foundation.log` | PASS |
| `safety-frames.log` | PASS |
| `safety-inspect.log` | PASS |
| `safety-interface.log` | FAIL |
| `safety-kernel-bv.log` | FAIL |
| `safety-last-macro.log` | FAIL |
| `safety-local.log` | PASS |
| `safety-macro-memory.log` | FAIL |
| `safety-macro-target-v2.log` | FAIL |
| `safety-macro-target.log` | FAIL |
| `safety-macro00-all.log` | FAIL |
| `safety-macro00-v2.log` | FAIL |
| `safety-macro00-v3.log` | FAIL |
| `safety-macro00-v4.log` | FAIL |
| `safety-macro00-v5.log` | FAIL |
| `safety-macro00-v6.log` | FAIL |
| `safety-macro00-v7.log` | FAIL |
| `safety-macro00-v8.log` | FAIL |
| `safety-macro00-v9.log` | PASS |
| `safety-macro00.log` | FAIL |
| `safety-macros-all.log` | FAIL |
| `safety-macros-second.log` | FAIL |
| `safety-memory-operands.log` | FAIL |
| `safety-monitor.log` | PASS |
| `safety-newline-chunk.log` | FAIL |
| `safety-newline-data.log` | FAIL |
| `safety-newline-data2.log` | PASS |
| `safety-newline-exec.log` | FAIL |
| `safety-newline-exec2.log` | FAIL |
| `safety-predicates.log` | FAIL |
| `safety-prefix.log` | FAIL |
| `safety-regions.log` | FAIL |
| `safety-selfcontained.log` | FAIL |
| `safety-source.log` | FAIL |
| `safety-trace.log` | FAIL |
