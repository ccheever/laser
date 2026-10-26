# Root call-site source rows

[observed] Lane start: `2026-10-26T12:17:30Z` (`date -u`). Baseline is
the supplied `sc-s4sp` merge. Proof cutoff: `14:32:30Z`; deadline:
`14:47:30Z`. No staging or commit is authorized.

[observed] Orientation used the local `llp-orient` and `style` skills,
`CLAUDE.md`, the rules/scope fence, LLP 0000, LLP 0002.003 §§11.5/11.7/11.8,
SEARCH/LOWERING, the V2 split/facts/report, and CPREP's residual/assembly
handoff. Foundation is empty. The frozen IR, canonical theorem definitions,
S3, `Prep/Scan*`, and `V2/RootJoint/` are outside this lane's edit scope.

[observed] This worktree initially lacked build artifacts. A targeted build
started rebuilding base dependencies and was interrupted through its recorded
foreground session (exit 130). APFS clone copies of the existing
`sc-s4cprep/{validator,validator-s4shape}/.lake/build/` populated this worktree's
own caches. No other worktree was written, and no cache was deleted.

[observed] Shared outer-loop coverage milestone, `2026-10-26T12:34:07Z`
(time of the surrounding check; final locator build succeeded afterwards):
`RootCoverage` reconstructs all seven S3 stage contexts, the decreasing
outer-loop iteration trace, and source interval location. It also excludes
pending calls after the completed EOF stage. This closes global *stage*
coverage, not the finer resource/context origins required by the four rows.

[inferred] Proof choice: preserve strict intermediate source intervals of the
existing S3 paths, transport their outer continuation with `outerSuffix`,
and compare actual calls by finite syntax certificates. No whole-function
normalization, extra public precondition, target execution, or call-budget
assumption is introduced. The existing post-call head certificate rejects
loop exits; a call-only certificate is being proved to support the real
break/continue routes.

## One-hour checkpoint

[observed] Recorded `2026-10-26T13:17:38Z` (`date -u`). Closed and built:
shared actual S3 stage trace/global source locator; all four resource rows
through initialization; all four through the complete EOF stage; the global
repeated EOF-dedent emit occurrence; isolated physical-front coverage (including
all trim calls); root empty-caller provenance; general isolated-segment and
call-only-tail transport; global assembly from smaller S3 stage rows.
The complete physical-stage resource row is in its last namespace-resolution
fix at this checkpoint. None of the four *global* RootSourceResources fields
is yet unconditional.

[observed] Open stage rows after physical: snapshot, indentation/scan, recovery,
and structural success. Their existing S3 state/resource contracts remain
unchanged. [inferred] Revised remaining estimate: 1.5–3 lane-hours, dominated by
retaining source coverage inside indentation's push/pop/dedent paths. Continue
proving to `14:32:30Z`; do not stop at the estimate.

## Repeated EOF dedent milestone

[observed] `2026-10-26T13:00:18Z` (`date -u` immediately after the successful
build): `lake build S4Shape.V2.Prep.RootEofDedentClosed --log-level=error`
passes, 4,508 jobs including dependencies. `root_eof_dedent_context_origins`
and `root_eof_dedent_source_row : RootEmitSourceRow .eofDedent` have only
`propext`, `Classical.choice`, `Quot.sound`. Every iteration is covered by
the S3 remaining-debt induction; scalar admission, the single emit body, the
actual back edge, the enabled EOF prefix and the call-free dedent tail are
all proved. No EOF-dedent origin hypothesis remains.

[observed] `RootTrimLocal.root_trim_local_arguments` builds: every trim in
an isolated physical-line front equals the constructed S3 checkpoint and has
the original ordered/in-bounds arguments. This is a local coverage theorem;
the global trimmed source row remains open. `RootActivation.root_source_callers`
proves empty callers at every same-frame root cut, without adding a premise.

[observed] `ps -o pid,ppid,rss,command -ax` is denied by the sandbox. The
largest new individual Lean elaboration so far is a few seconds; the package
retains its 30,000 MB heap cap. No process is claimed to have a measured peak.

## Interface requests

[observed] All four `RootSourceResources` fields are now closed in
`RootClosed.lean`; all six outer-loop stage rows are supplied internally.
The shared conditional entrypoint `SourceAssembly.root_call_sites_of_origins`
was left untouched under the lane fence. Its conclusion is discharged by
`root_call_sites_closed interface lookups`, with no origin hypotheses.

[inferred] Exact consumer wiring (orchestrator-owned shared edit):

```lean
import S4Shape.V2.Prep.RootLiteClosed
-- Generic root CallSites:
exact root_call_sites_closed interface lookups
-- Literal root CallSites / LiteWire.RootCallSites:
exact lite_wire_root_call_sites_closed
-- Existing combined prep assembly, with only scan resources left:
exact lite_call_sites_of_scan_resources scanResources
-- Existing resource-bundle consumer:
exact root_source_resources_closed
```

[observed] `root_prepared_rows_closed` supplies generic prepared root rows.
`root_emit_occurrence_rows_closed` supplies all six emit occurrences, including
explicit aliases for the five requested non-final cases. The older optional
`RootScanOrigins` and four non-EOF `RootEmitContextOrigins` representations are
not needed by these closed theorems; no proof of those redundant provenance
interfaces is claimed. The repeated EOF-dedent context-origin theorem itself
is closed as recorded above.

[inferred] Import `RootAudit` from the shared audit when integrating this
lane. It checks all 62 new implementation modules; the audit itself is the
63rd new Lean module.

## Completion and remaining headline hypotheses

[observed] Physical stage closed/build recorded `2026-10-26T13:19:05Z`;
structural-success stage `13:33:41Z`; snapshot `13:45:09Z`; refusal recovery
was built before the `13:52:44Z` check. The complete pop/dedent branch built
before `14:04:06Z`. All four global source rows and literal root CallSites
built at `2026-10-26T14:05:07Z` (`date -u`). This precedes the planned
`14:32:30Z` proof cutoff; no open root sub-row or revised estimate remains.

[observed] After this lane and the already-closed vendor row, the exact
remaining argument of `S4V2R.Lite.lite_recipe_refines_of_call_sites` is
`scan : LiteWire.ScanCallSites`, whose three fields are:

```lean
number : CallSites Lite.program numberRow (Sync (fun _ _ _ => False) [])
  Unit LiteWire.numberCallees (fun _ => True)
template : CallSites Lite.program templateRow (Sync templateWrites [])
  Bool LiteWire.templateCallees (fun _ => True)
scan : CallSites Lite.program Lite.scanRow (Sync scanWritesFor scanMutable)
  Lite.ScanCall Lite.scanCallees (fun _ => True)
```

[observed] The actual substitution is:

```lean
S4V2R.Lite.lite_recipe_refines_of_call_sites
  lite_vendor_call_sites scan lite_wire_root_call_sites_closed
```

[observed] `/tmp/croot-headline.lean` compiles this exact substitution in
`validator-s4v2r/`; its `#print axioms` lists exactly `propext`,
`Classical.choice`, `Quot.sound`. This was checked before the
`2026-10-26T14:11:21Z` timestamp. The temporary check is not a repository edit.
`RootLiteClosed.lite_root_refines_of_scan_call_sites` proves the corresponding
unchanged-callee root refinement with exactly that scan bundle. This lane
makes no claim about sc-s4cscan's simultaneous progress.

## Decisions beyond the brief

[inferred] Carry one `RootCoveredPath` through S3 stage composition, with an
explicit step-count witness for source cuts, rather than strengthen S3 itself.
Keep `RootSourceAt` separate to discharge global policies at local calls.

[inferred] Isolate normal S3 checked blocks and transport their bottom
continuation using `outerSuffix`; use an artificial call-free loop/return
sentinel only for syntax uniqueness. These are internal proof devices, not
new program, theorem, contract, frame, or call-site assumptions.

[inferred] Retain allocation-counter equality through call-free recovery;
carry coverage as an invariant in S3's existing range driver for repeated
dedent emissions. Split new proof files by these reusable boundaries.

[inferred] Supply closed resource rows directly to the existing assembly;
proving the older, stronger origin representation as well is unnecessary
for the root CallSites conclusion. Leave shared consumers to the orchestrator.

[inferred] Add `RootAudit.lean` as the requested admission verification for
all new root proof/definition cones. Do not modify the shared package audit
or consumer modules; give the orchestrator the exact imports above.

[observed] APFS clone copies from sc-s4sp additionally warmed this worktree's
`validator-s4homes` and `validator-s4v2r` caches for the literal headline
integration check. Other worktrees were read only.

## Files created

[observed] No tracked source file was edited. New proof modules below all live
under `validator-s4shape/S4Shape/V2/Prep/`; this notes file is the only new
non-Lean file. No file was staged or committed.


- `RootActivation.lean`
- `RootAtomicCoverage.lean`
- `RootAudit.lean`
- `RootCallFreeCoverage.lean`
- `RootCallFreeEpoch.lean`
- `RootCallUniqueness.lean`
- `RootChoiceCoverage.lean`
- `RootClearLoopCoverage.lean`
- `RootClosed.lean`
- `RootCoverage.lean`
- `RootCoveredPaths.lean`
- `RootCoveredStages.lean`
- `RootDeclarationCallCoverage.lean`
- `RootDeclarationCoverage.lean`
- `RootDeclarationPrepCoverage.lean`
- `RootDeclarationYesCoverage.lean`
- `RootDedentBodyCoverage.lean`
- `RootDedentLoopCoverage.lean`
- `RootEmitCallCoverage.lean`
- `RootEofAdmission.lean`
- `RootEofBodyCoverage.lean`
- `RootEofDedentClosed.lean`
- `RootEofLoopCoverage.lean`
- `RootEofLoopEntry.lean`
- `RootEofResources.lean`
- `RootFallbackCoverage.lean`
- `RootFlowAfterTarget.lean`
- `RootFlowTails.lean`
- `RootIndentEmitCoverage.lean`
- `RootIndentEqualCoverage.lean`
- `RootIndentFinishCoverage.lean`
- `RootIndentNestedCoverage.lean`
- `RootIndentPushCoverage.lean`
- `RootIndentTabCoverage.lean`
- `RootIndentationCoverage.lean`
- `RootInitCoverage.lean`
- `RootIsolatedSegments.lean`
- `RootLiteClosed.lean`
- `RootLocalPrefix.lean`
- `RootNewlineCoverage.lean`
- `RootNormalDedentCoverage.lean`
- `RootPhysicalCoverage.lean`
- `RootPhysicalFrontCoverage.lean`
- `RootPopDedentCoverage.lean`
- `RootPopPrepareCoverage.lean`
- `RootRangeCoverage.lean`
- `RootRecoveryAdvance.lean`
- `RootRecoveryBreak.lean`
- `RootRecoveryCoverage.lean`
- `RootRecoveryDepth.lean`
- `RootRecoveryFields.lean`
- `RootRecoveryFinish.lean`
- `RootRecoveryIncrement.lean`
- `RootRecoveryPrimitives.lean`
- `RootRecoveryRestore.lean`
- `RootReinsertCoverage.lean`
- `RootScanTailCoverage.lean`
- `RootSnapshotBlocks.lean`
- `RootSnapshotCoverage.lean`
- `RootStructuralBlocks.lean`
- `RootStructuralCoverage.lean`
- `RootSuccessCoverage.lean`
- `RootTrimLocal.lean`

## Final verification

[observed] All Lean commands below use `LEAN_NUM_THREADS=1`; direct Lean
commands use `-M 30000`. Commands were foreground and sequential; the Node
check ran alongside one audit. Detailed successful outputs are copied to
ignored `validator-s4shape/raw/croot-final/`.

| Command / directory | Result |
| --- | --- |
| `lake build S4Shape.V2.Prep.RootClosed --log-level=error`, shape | Pass, 4,597 jobs; all four source rows, five explicit emit rows, root CallSites and prepared rows |
| `lake build S4Shape.V2.Prep.RootAudit --log-level=error`, shape | Pass, 4,614 jobs; all 63 new Lean files built, including LiteWire wiring |
| `lake env lean -M 30000 S4Shape/V2/Prep/RootAudit.lean`, shape | Pass, 62 implementation modules, 500 theorem cones, 96 definition cones; zero admissions; standard three axioms only |
| `lake build --log-level=error`, shape | Pass, 4,789 jobs; unchanged default package audit |
| `lake env lean -M 30000 S4Shape/V2/Axioms.lean`, shape | Pass, 79 canonical result cones, 27 encoding blocks; zero admissions; existing five semantic row families explicit |
| `lake build --log-level=error`, validator | Pass, 4,394 jobs; unchanged S3/literal receipt build |
| `lake env lean -M 30000 Validator/S3/Axioms.lean`, validator | Pass; zero admissions, 26,632 reachable declarations, 127 owned declarations, 1,501 kernel-audited Lean sources; no project overrides |
| `lake env lean -M 30000 /tmp/croot-headline.lean`, v2r | Pass; canonical recipe refinement with only the scan bundle; exactly standard three axioms |
| `npm run check`, repository root | Pass; 7 budget categories, 22/22 regressions, issue format, 128 LLP docs / 4,208 refs / 6,142 tracked files; zero errors or unchecked refs |
| Python source/fence/whitespace check | Pass; 63 new Lean modules, maximum 211 lines, precise LLP refs, zero forbidden admission constructs, all files in the lane fence |
| `git diff --check`; frozen/S3/Scan/RootJoint diff; cached diff | Pass; no tracked edits, forbidden-tree changes, or index changes |

[observed] Development used targeted `lake build S4Shape.V2.Prep.Root…`
commands for the individual modules in the manifest above. Transient
elaboration errors were repaired; the complete build and kernel-cone audit
above include every retained module. The final whitespace check initially
caught five trailing spaces; they were removed, their modules rebuilt, and
the full new-cone audit rerun successfully.

[observed] The npm checker inspects tracked files. These 64 new files remain
untracked because this lane is forbidden to stage. The orchestrator must
rerun npm checks after adding them. The new Lean files were independently
compiled and audited here.

[observed] An additional fresh `lake build S4V2R.Lite.CallSites
--log-level=error` in v2r was interrupted through its foreground session
(exit 130) at `2026-10-26T14:28:49Z`. It had passed all 18 function frame and
validation modules, all literal lowering modules, and reached labelled-image
rebuilding (5,412/5,505 scheduled jobs; no failure). This redundant full-image
rebuild is not claimed as passing. The requested shape default/package audit,
S3 gate, new root audit and direct literal headline substitution already pass.
No root proof or source row remains open.

[observed] Interrupting the extra rebuild removed an invalidated labelled
artifact, so an immediate direct headline recheck reported missing
`Stage/Labelled/F06.olean` (exit 1), rather than a theorem/type error. The
same warm sc-s4sp homes/v2r cache copies were restored and the direct headline
check rerun successfully at `2026-10-26T14:30:05Z`; its dependencies are again
exactly the standard three axioms. No source tree was changed by this repair.

[observed] Final `npm run check` passed again: 7 budget categories, 22/22
regressions, issue formatting, 128 LLP documents / 4,209 references / 6,143
tracked files; zero errors or unchecked references. Final lane-fence,
source-cap, admission-syntax, whitespace, tracked-tree and index checks pass.

[observed] End timestamp (`date -u`): `2026-10-26T14:31:21Z`.
All root proof work completed before the planned 2h15m cutoff; the cutoff
checkpoint was not reached. The lane ends with no root hypotheses or open
sub-rows, no staging or commit, and only the scan bundle plus orchestrator
consumer/audit imports remaining outside this lane.
