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

## Round 2

[observed] Start: **2026-10-26 15:28:29 UTC** (`date -u`), supplied
`sc-s4sp` / `eeaff2fd` baseline. One-hour checkpoint is 16:28:29 UTC;
proof cutoff is 17:43:29 UTC; hard deadline is 17:58:29 UTC. No index
mutation or commit is authorized. Read the required rules, scope fence,
LLP orientation/style instructions and the S4 governing sources.

[observed] The initial cache copy from `sc-s4vroot` predated the merged
`S4Shape/Local.lean` relation. Its targeted build was interrupted through
its recorded foreground session (exit 130); APFS clone copies of
`sc-s4sp/{validator,validator-s4shape}/.lake/build/` supplied the matching
warm caches. No other worktree was changed, and no cache was deleted.

[observed] At **15:47:55 UTC**, the new `CallsObstruction` module built.
`prepared_root_caller_bound` derives **375 ≤ the target callee allocation
counter** from any actual `PreparedPair` whose source caller is the frozen
root. `trimmed_caller_bound` consequently requires **249 ≤ the target
caller counter** (trimmed_end allocates 126 locals). V2's root allocates
80 locals. The original cardinality obstruction is already documented and
proved in `V2/RootMemory/CallCellMap.lean`; separating root identities from
cell identities in the merged relation did not remove this distinct issue.

[observed] `no_v2_prepared_lookups` is also proved: the generic
`RootClosed.root_call_sites_closed` adapter cannot be instantiated at
`shapeProgram`, because `PreparedLookups.scan` requires the unchanged
455-local scan while the literal V2 scan has 88 locals. The generic theorem
remains valid and useful for its original V2-lite consumer.

[inferred] The existing six-field `RootJoint.Subrows` cannot be assumed to
be inhabitable merely because their source executions are identical. This
round is checking a concrete paired-state counterexample before changing any
of those interfaces. A direct helper execution/return relation can avoid
owning every dead source caller cell. The existing `RootMemory.DirectEmit`
proof is being reused to retain complete checked prefixes and caller effects
for that repair. No existing interface or scan-lane file has been changed.

[observed] **15:55:01 UTC:** `CallsInput` closes the unconditional
`RootJoint.no_subrows : ¬ RootJoint.Subrows` with exactly `propext`,
`Classical.choice`, and `Quot.sound`. `CallsCounterexample` first derives
`InputContract lexerS3 a memory → ¬ Physical.TrimCalls`. `CallsInput`
constructs an admitted empty input with 64 newline padding bytes, the exact
309-byte threshold pool, aligned/disjoint original regions and arbitrary
output bytes. Thus this is a concrete refutation of the *local call interface*,
not an estimate that the intended proof may be expensive. The local trim
quantifier permits the source-current state and compact target projection
used by the counterexample; it carries no source reachability premise.

[observed] **16:07:35 UTC:** direct replacements for all three emit consumers
build in `CallsEmitReplay`. `declaration` has the old emit consumer's exact
checked-call/post conclusion without prepared-call or EmitRefines premises.
`push` and `dedent` retain the old context/stack/path conclusions; push takes
its target code inputs explicitly. `PushStores.push_stores_pair` already
returns these target inputs, but the old `PushEmit.Calls`/consumer drops them.
The three direct proofs retain actual safety, immutable memory, exact byte
and initialization models, full caller effects and non-ntok named reads.

[observed] **16:09:39 UTC:** temporary Lean audit passes for the first nine
new modules: **71 theorem cones, 12 definition cones, zero admissions,
standard axioms only**. **16:11:59 UTC:** the actual recipe type pin passes:
`lexer_shape_recipe_refines_of_rows` still takes exactly one `SemanticRows`
bundle (the five fields below). `canonical_refines_of_joint` still requires
`Subrows` plus the three scan fields. These statements have not been weakened
or presented as scan-only refinements.

[observed] Read-helper work continues after the decisive interface finding.
At **16:19:31 UTC**, `CallsReadTransport` and `CallsReadCallers` build:
source syntax excludes frame transfers inside isolated no-call helper paths;
actual steps, returned segments, safety, readiness and Effects transport to
an arbitrary suspended caller list. This is the reusable adapter needed by
trimmed_end and declaration, whose unchanged bodies contain no calls.

### Round-2 one-hour checkpoint

[observed] Checkpoint at **2026-10-26 16:28 UTC** (start 15:28:29).
Closed: the unconditional refutation of the original `Subrows`; V2's generic
PreparedLookups obstruction; exact direct replacements for declaration, push
and dedent emits, including their existing caller-consumer conclusions; and
no-transfer/caller-stack transport of isolated read-helper executions.
`CallsReadEntry.read_runs` builds and lifts the same source/target helper
execution witnesses under real caller stacks. Isolated scalar entry construction
and parent pool/resource transport are in their final local checks.

[observed] Open against the requested headline: original `Subrows` is false,
so no proof of its six fields can exist under the unchanged definitions.
The three non-emit interfaces need replacement with valid isolated/direct
helper calls; trim/declaration caller resumption and the inout scan adapter
remain to construct. The direct emit consumers need shared assembly rewiring,
and push must retain the already-proved target code inputs.

[inferred] Revised estimate for a complete replacement route: trim/declaration
30–60 minutes, scan inout/caller transport 60–120 minutes, assembly 15–30 minutes.
These are estimates, not a stop rule. Continue proving the read-call adapters
through the scheduled 17:43:29 cutoff; retain the original statements and their
proved obstruction for the orchestrator's interface repair.

[observed] **2026-10-26 16:46:34 UTC — five direct families closed.**
`CallsTrimReplay.trim_direct` and
`CallsDeclarationReplay.declaration_direct` now supply actual checked prefixes,
all existing postconditions, and both continuation tails. The declaration
`call_pair_direct` also matches the existing consumer's checked-statement
conclusion. The three direct emit replacements remain closed. The read-only
proof isolates each helper's entry, invokes the unchanged helper refinement,
restores actual callers, identifies scalar results using S3's existing summary,
and returns into each actual root. It preserves all old reads except the result
temporary and proves complete parent Effects. No total caller-cell map is used.

[observed] **16:48:44 UTC:** `CallsDirect.rows_of_scan` builds, assembling five
closed direct call families over the sole explicit `CallsDirect.scanCalls`
hypothesis. This is a replacement call bundle; it is not the original false
`Subrows`, and it is not wired into the canonical headline. The new push field
retains target refusal/bad-column inputs. The explicit scan statement is the
existing checked-call/`CallPost` consumer conclusion, under `ScanRefines`,
`ScanBoundary`, and the recovery-stage `StatePair`.

[observed] **16:51:41 UTC:** `CallsScanSource.source_call` builds with no scan
hypothesis. It executes the frozen root scan call using S3's proved scan
summary and reconstructs `Indentation.Scan.Resources` before refusal copying,
complete root Effect, result/bad-column inputs, and all fixed-name reads.

[observed] **16:53:56 UTC:** `CallsInoutEntry.borrowed_entries` builds. Given
actual source/target `CallSetup`, ready frames, equal parameter modes/formals,
buffers/constants, declared inout root partitions and public memory, it
constructs the isolated helper `EntryPair`. Its injective map owns only inout
cells; both suspended caller lists are empty. This avoids weakening the shared
`CellMap` or requiring cardinality for dead root temporaries.

[observed] **17:02:56 UTC:** `CallsNestedCallers`, `CallsNestedSyntax`,
`CallsNestedRuns`, `CallsNestedLiteral` and `CallsBorrowedRuns` build. Both
literal call graphs exclude calls to `lex_spans`. Complete paired helper
execution, AccessSafe, immutable memory, parent-stack scope and callee Effects
now restore beneath the actual root even when the helper makes nested calls.
Together with `CallsInoutEntry`, this closes the isolated-inout-map and nested
execution-transport components of the root scan adapter.

[observed] **17:06 UTC:** V2's own scan frame, complete root reservations and
actual call preparation build in `CallsV2ScanFrame`, `CallsV2ScanRoots`, and
`CallsV2ScanPrepare`. These use the literal 88-local scan, literal root arguments
`end@5725`/`pos@5780`, and the actual nine borrowed cells. They reuse S3's
relocation injectivity and complete-root arguments with V2's own checked
metadata, rather than requesting the unchanged 455-local helper lookup.

[observed] **17:18:10 UTC:** actual scan returns lift to complete root Effects
in `CallsScanEffects.parent_effects`; both actual scalar returns already close
in `CallsScanReturnSuccess.return_success`. `CallsScanForwarding` records the
nine exact parent/formal name pairs. `CallsBorrowedRead` proves unchanged reads
outside those borrows and equality of changed reads from the final mapped cells.

[observed] **17:26:40 UTC:** `CallsScanPair.returned_pair` closes the full
resumed stage `StatePair`. **17:27:46 UTC:**
`CallsScanSourceReturn.source_resources` identifies the actual returned source
call with `CallsScanSource.source_call` via `CallsNormalUnique`, reusing S3's
complete recovery resources. It does not rederive the scan contract.

[observed] **17:29:14 UTC — all six corrected direct call families closed.**
`CallsClosed.scan_return_post`, `direct_scan_calls`, and
`direct_rows : CallsDirect.Rows` build. There are no hypotheses on `direct_rows`;
its scan field accepts the given `ScanRefines`, as the intended root assembly
requires. The source and target calls are actual checked executions and returns,
with complete parent Effects and recovery resources. Push retains its necessary
target code inputs. This is a fully proved replacement bundle, not an inhabitant
of the refuted original `Subrows`.

[observed] **17:29:45 UTC:** final temporary kernel audit passes for **49 new
modules** (exact theorem/definition counts below), zero admissions and only
`propext`, `Classical.choice`, `Quot.sound`. Both `direct_rows` and `no_subrows`
are checked in the same environment. The latter explains why the original
requested `RootJoint.subrows : Subrows` is not supplied.

### Interface requests (Round 2)

[inferred] The orchestrator should replace the six prepared-call requirements
with the six `CallsDirect` execution propositions and consume `direct_rows`.
The old `PreparedPair` requirements cannot be proved: their injective map owns
all 375 suspended source cells. Do not weaken the shared `CellMap` to hide this
problem. Preserve the old definitions under legacy names if keeping the
counterexample receipt after the interface repair.

The concrete consumer replacements are:

| Existing consumer | Closed replacement | Assembly change |
| --- | --- | --- |
| `Physical.trim_call` | `Physical.trim_direct` (`CallsTrimReplay`) | Extract the same `TrimPost` from its two checked prefixes, then form the existing Path/byte-prefix result. |
| `SnapshotCopy.Declaration.call_pair` | `SnapshotCopy.Declaration.call_pair_direct` (`CallsDeclarationReplay`) | Remove the prepared declaration-call argument. |
| `SnapshotCopy.Declaration.emit_call` | `CallsEmitReplay.declaration` | Remove prepared emit and EmitRefines arguments. |
| `Indentation.Scan.call_pair` | `direct_scan_calls` (`CallsClosed`) | Retain `ScanRefines`; remove the prepared scan-call argument. Its checked-call/CallPost conclusion is the same. |
| `Indentation.PushEmit.replay` | `CallsEmitReplay.push` | Pass both `codesF` and `codesV` from `push_stores_pair`; remove prepared emit and EmitRefines arguments. |
| `Indentation.Dedent.call_replay` | `CallsEmitReplay.dedent` | Remove prepared emit and EmitRefines arguments. |

[inferred] Avoid import cycles while wiring: several new direct proofs import
existing modules for `TrimPost`, `CallPost`, `EmitPost`, emit Post definitions,
and literal call syntax. Move those definitions into lower contract modules,
or split them from the old consumers before importing the new proofs there.
Only the orchestrator should perform that shared assembly refactor. No scan-lane,
LiteWire, original Canonical, or recipe source was edited in this lane.

[inferred] Remaining assembly estimate: 20–40 minutes for interface splitting,
consumer wiring, and the scan-only canonical/recipe wrappers, followed by their
audits. No direct root-call sub-row remains open in the replacement bundle.

### Exact remaining recipe hypotheses (Round 2)

[observed] The actual recipe headline is unchanged:

```lean
S4V2R.V2.lexer_shape_recipe_refines_of_rows
  (semantic : S4Shape.V2.SemanticRows) :
  Refines lexerS3 shapeRecipeImage.toArtifact
```

That one bundle has exactly these five fields (names in `S4Shape.V2` unless
qualified):

```lean
scanProgress : EmitRefines → IdentRefines →
  Completes LaserFragment.fn_934 shapeScan ScanPre
scanValues : EmitRefines → IdentRefines →
  ValuesAgree LaserFragment.fn_934 shapeScan ScanPre
scanMemory : EmitRefines → IdentRefines →
  MemoryAgrees LaserFragment.fn_934 shapeScan ScanPre scanWritesFor scanMutable
rootProgress : EmitRefines → ScanRefines → RootCompletes
rootMemory : EmitRefines → ScanRefines → RootMemoryAgrees
```

[observed] `RootJoint.canonical_refines_of_joint` still takes the original
`Subrows` plus the three scan fields. Therefore the requested scan-only canonical
and recipe restatements are **not done**. Publishing such a restatement through
the original refuted bundle would be vacuous. The closed replacement call bundle
is ready for the shared assembly repair above. Static, encoding, emit and ident
rows introduce no separate remaining recipe hypotheses.

### Round-2 changed-file inventory

[observed] Changed existing file: this `Prep/CROOT-NOTES.md`. Created the following Lean modules under `S4Shape/V2/RootJoint/`; no other tracked source changed.

| Created module | Lines |
| --- | ---: |
| `CallsBorrowedRead.lean` | 56 |
| `CallsBorrowedRoots.lean` | 32 |
| `CallsBorrowedRuns.lean` | 62 |
| `CallsClosed.lean` | 38 |
| `CallsCounterexample.lean` | 95 |
| `CallsDeclarationPrepared.lean` | 103 |
| `CallsDeclarationReplay.lean` | 62 |
| `CallsDeclarationRuns.lean` | 59 |
| `CallsDirect.lean` | 86 |
| `CallsEmitFamilies.lean` | 123 |
| `CallsEmitPair.lean` | 99 |
| `CallsEmitReplay.lean` | 80 |
| `CallsEmitRun.lean` | 102 |
| `CallsEmitSource.lean` | 95 |
| `CallsInoutEntry.lean` | 114 |
| `CallsInput.lean` | 50 |
| `CallsNestedCallers.lean` | 125 |
| `CallsNestedLiteral.lean` | 26 |
| `CallsNestedRuns.lean` | 74 |
| `CallsNestedSyntax.lean` | 131 |
| `CallsNormalUnique.lean` | 28 |
| `CallsObstruction.lean` | 75 |
| `CallsProjection.lean` | 146 |
| `CallsReadCallers.lean` | 96 |
| `CallsReadEntry.lean` | 105 |
| `CallsReadTransport.lean` | 97 |
| `CallsRootResources.lean` | 67 |
| `CallsScalarPair.lean` | 53 |
| `CallsScalarReturn.lean` | 98 |
| `CallsScalarState.lean` | 31 |
| `CallsScanEffects.lean` | 49 |
| `CallsScanForwarding.lean` | 41 |
| `CallsScanPair.lean` | 55 |
| `CallsScanPost.lean` | 48 |
| `CallsScanPrepared.lean` | 151 |
| `CallsScanResume.lean` | 58 |
| `CallsScanReturnSuccess.lean` | 42 |
| `CallsScanRuns.lean` | 45 |
| `CallsScanSource.lean` | 118 |
| `CallsScanSourceReturn.lean` | 40 |
| `CallsScanTarget.lean` | 39 |
| `CallsSingleReturn.lean` | 40 |
| `CallsTrimPrepared.lean` | 104 |
| `CallsTrimReplay.lean` | 59 |
| `CallsTrimRuns.lean` | 59 |
| `CallsV2ScanFrame.lean` | 295 |
| `CallsV2ScanInputs.lean` | 122 |
| `CallsV2ScanPrepare.lean` | 126 |
| `CallsV2ScanRoots.lean` | 101 |

[observed] Total: 49 modules / 4000 lines; maximum 295 lines in one module. Every module has its LLP reference; all pass the 1,500-line cap, admission/override syntax check and whitespace check.

### Round-2 verification results

[observed] The foreground command ledger is `/tmp/croot-r2-verification.jsonl`; individual logs are `/tmp/croot-r2-*.log`. The following table records each distinct verification command, including development failures before the final successful check. Commands run in `validator-s4shape/` unless identified below. `A/F` means total attempts / failed attempts; a final PASS is a completed check, not a claim that every development attempt passed.

| Command | A/F | Last result | Peak GiB |
| --- | ---: | --- | ---: |
| `lake build …RootJoint.CallsObstruction …RootJoint.CallsProjection --log-level=error` | 1/1 | FAIL (superseded; see below) | 2.051 |
| `lake build …RootJoint.CallsCounterexample --log-level=error` | 1/1 | FAIL (superseded; see below) | 2.059 |
| `lake build …RootJoint.CallsInput --log-level=error` | 3/3 | FAIL (superseded; see below) | 2.066 |
| `lake build …RootJoint.CallsInput …RootJoint.CallsEmitRun --log-level=error` | 2/2 | FAIL (superseded; see below) | 2.33 |
| `lake build …RootJoint.CallsInput …RootJoint.CallsEmitSource --log-level=error` | 1/1 | FAIL (superseded; see below) | 2.33 |
| `lake build …RootJoint.CallsEmitPair --log-level=error` | 2/1 | PASS | 1.614 |
| `lake build …RootJoint.CallsEmitFamilies --log-level=error` | 2/1 | PASS | 1.623 |
| `lake build …RootJoint.CallsEmitReplay --log-level=error` | 1/0 | PASS | 1.572 |
| `lake env lean -M 30000 /tmp/croot-r2-audit.lean` | 1/0 | PASS | 1.894 |
| `lake build S4V2R.V2.Assembly --log-level=error` | 1/0 | PASS | 0.0 |
| `lake env lean -M 30000 /tmp/croot-r2-recipe-type.lean` | 1/0 | PASS | 2.235 |
| `lake build …RootJoint.CallsReadTransport --log-level=error` | 1/1 | FAIL (superseded; see below) | 1.352 |
| `lake build …RootJoint.CallsReadCallers --log-level=error` | 1/0 | PASS | 1.631 |
| `lake build …RootJoint.CallsReadEntry --log-level=error` | 1/1 | FAIL (superseded; see below) | 1.355 |
| `lake build …RootJoint.CallsRootResources --log-level=error` | 3/2 | PASS | 1.529 |
| `lake build …RootJoint.CallsTrimPrepared --log-level=error` | 3/2 | PASS | 1.778 |
| `lake build …RootJoint.CallsScalarReturn --log-level=error` | 4/3 | FAIL (superseded; see below) | 1.561 |
| `lake build …RootJoint.CallsTrimRuns --log-level=error` | 2/1 | PASS | 1.517 |
| `lake build …RootJoint.CallsDeclarationPrepared --log-level=error` | 1/1 | FAIL (superseded; see below) | 1.718 |
| `lake build …RootJoint.CallsDeclarationPrepared …RootJoint.CallsScalarReturn --log-level=error` | 1/1 | FAIL (superseded; see below) | 1.743 |
| `lake build …RootJoint.CallsScalarPair --log-level=error` | 3/2 | PASS | 7.439 |
| `lake build …RootJoint.CallsDeclarationRuns --log-level=error` | 2/1 | PASS | 1.74 |
| `lake build …RootJoint.CallsScalarState --log-level=error` | 1/0 | PASS | 1.516 |
| `lake build …RootJoint.CallsTrimReplay --log-level=error` | 3/2 | PASS | 1.731 |
| `lake build …RootJoint.CallsDeclarationReplay --log-level=error` | 1/0 | PASS | 1.729 |
| `lake build …RootJoint.CallsDirect --log-level=error` | 1/0 | PASS | 1.527 |
| `lake build …RootJoint.CallsScanSource --log-level=error` | 2/1 | PASS | 1.762 |
| `lake build …RootJoint.CallsInoutEntry --log-level=error` | 4/3 | PASS | 1.535 |
| `lake build …RootJoint.CallsNestedCallers --log-level=error` | 2/1 | PASS | 1.669 |
| `lake build …RootJoint.CallsNestedSyntax --log-level=error` | 3/2 | PASS | 1.58 |
| `lake build …RootJoint.CallsNestedRuns --log-level=error` | 5/3 | PASS | 1.724 |
| `lake build …RootJoint.CallsNestedLiteral --log-level=error` | 2/1 | PASS | 1.817 |
| `lake build …RootJoint.CallsBorrowedRuns --log-level=error` | 1/0 | PASS | 1.215 |
| `lake build …RootJoint.CallsV2ScanFrame --log-level=error` | 2/1 | PASS | 1.829 |
| `lake build …RootJoint.CallsV2ScanRoots --log-level=error` | 1/0 | PASS | 2.419 |
| `lake build …RootJoint.CallsV2ScanPrepare --log-level=error` | 1/0 | PASS | 3.059 |
| `lake build …RootJoint.CallsV2ScanInputs --log-level=error` | 2/1 | PASS | 1.746 |
| `lake build …RootJoint.CallsBorrowedRoots --log-level=error` | 1/0 | PASS | 1.495 |
| `lake build …RootJoint.CallsScanPrepared --log-level=error` | 3/2 | FAIL (superseded; see below) | 1.895 |
| `lake build …RootJoint.CallsScanRuns --log-level=error` | 2/1 | PASS | 1.865 |
| `lake build …RootJoint.CallsScanResume --log-level=error` | 1/0 | PASS | 1.868 |
| `lake build …RootJoint.CallsSingleReturn --log-level=error` | 1/0 | PASS | 1.555 |
| `lake build …RootJoint.CallsScanReturnSuccess --log-level=error` | 1/0 | PASS | 1.903 |
| `lake build …RootJoint.CallsScanEffects --log-level=error` | 3/1 | PASS | 7.453 |
| `lake build …RootJoint.CallsScanPost --log-level=error` | 1/0 | PASS | 1.757 |
| `lake build …RootJoint.CallsScanTarget --log-level=error` | 2/1 | PASS | 1.68 |
| `lake build …RootJoint.CallsScanForwarding --log-level=error` | 2/1 | PASS | 1.741 |
| `lake build …RootJoint.CallsBorrowedRead --log-level=error` | 2/1 | PASS | 1.736 |
| `lake build …RootJoint.CallsScanPair --log-level=error` | 2/1 | PASS | 7.428 |
| `lake build …RootJoint.CallsNormalUnique --log-level=error` | 2/1 | PASS | 0.387 |
| `lake build …RootJoint.CallsScanSourceReturn --log-level=error` | 2/1 | PASS | 1.647 |
| `lake build …RootJoint.CallsClosed --log-level=error` | 2/1 | PASS | 1.742 |
| `lake env lean -M30000 /tmp/croot-r2-audit.lean` | 1/0 | PASS | 1.894 |
| `npm run check` | 1/0 | PASS | 0.045 |

[observed] Final default builds, run from their respective package directories:

| Command / directory | Result | Completion UTC |
| --- | --- | --- |
| `lake build --log-level=error`, `validator-s4shape/` | PASS, 4,789 jobs; package canonical audit included | 17:31:02 |
| `lake build --log-level=error`, `validator-s4v2r/` | PASS, 5,691 jobs; exact recipe admission/source/literal audits included | 17:33:00 |
| `lake build --log-level=error`, `validator/` | PASS, 4,394 jobs; S3 audit and default targets included | 17:32:12 |

[observed] Final `lake env lean -M30000 /tmp/croot-r2-audit.lean` passes:
**49 modules, 461 theorem cones, 123 definition cones**, zero admissions,
standard three axioms only. This checks every theorem/definition owned by each
new module, including both the positive direct bundle and the original-interface
counterexample. The older nine-module audit passed before the further proofs.

[observed] Final `npm run check` passes: 7 budget categories, **22/22**
regressions, issue formatting, **128 LLP docs / 4,414 references / 6,349 files**,
zero errors or unchecked references. New Lean files remain unstaged as requested;
tracked-file caps therefore need the orchestrator's required rerun after adding
them. This lane separately checked every new file's cap, references, admission
syntax and whitespace.

[observed] `git diff --check`, `git diff --cached --quiet`, and the protected-source
`git diff --exit-code` checks pass. No frozen IR, validator/S3 source, `Prep/Scan*`,
`ScanJoint/`, `LiteWire*`, or recipe source changed. HEAD remains `eeaff2fd`.
No commit, staging, checkout, reset, stash, push, or remote command was performed.

[inferred] Decisions beyond the brief: preserve the original false interfaces
and prove their obstruction; build a separate direct execution bundle; isolate
scalar/inout helper entries and restore actual callers instead of weakening the
shared cell map; retain push's already-available target code inputs; reuse S3's
checked source scan by continuation uniqueness. None is presented as a human
ratification of a language-design change.

[observed] Proof work finished at **17:29:14 UTC**, after closing all six
replacement families. The scheduled **17:43:29 UTC** proof cutoff was not needed;
final checks and this report followed. The initial cache rebuild was interrupted
(exit 130) before the ledger; development Lean errors are recorded in the table.
The first temporary source-fence script rejected a valid §11.7 reference because
it required only §11.8; correcting that audit driver yielded the final PASS with
no source change. Maximum recorded Lean RSS was **7.453 GiB**; no 40-GiB resource
interrupt occurred.

[observed] The final recipe signature pin was rerun from `validator-s4v2r/`:
`lake env lean -M30000 /tmp/croot-r2-recipe-type.lean` — PASS at
**17:34:50 UTC**. It prints the actual recipe and canonical signatures and their
standard-axiom closure. Commands whose last standalone development attempt is
marked superseded in the table were rebuilt successfully through later targets
and included in the final 49-module audit; no failed module is left in the tree.

[observed] The one-hour check was recorded at **16:28:18 UTC** (11 seconds before
the planned 16:28:29 checkpoint); its closed/open goals and revised estimate are
above. Start **15:28:29 UTC**; direct-family closure **17:29:14 UTC**; final checks
finish below. The 2h15m and 2h30m deadlines were not reached.

[observed] Final handoff `npm run check` passes again (same 22/22 regressions, 128 docs / 4,414 refs / 6,349 files; zero errors/unchecked), followed by clean whitespace/index checks. End timestamp (`date -u` equivalent UTC system clock): **2026-10-26 17:36:34 UTC**.
