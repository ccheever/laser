# Third capacity-error resumption

[observed] Restart: `2026-10-26T08:49:23Z` (`date -u`). Recovered the
49 untracked `V2/Prep/` modules (4,803 lines) and the shared tracked repair.
The new proof cutoff is 11:04:23 UTC; final deadline is 11:19:23 UTC.

[observed] Target 1 revalidated at `2026-10-26T08:50:00Z`: exhaustive
module-name conversion builds all 469 V2/Callee modules (4,853 jobs).
Default `lake build --log-level=error` and its package audit pass (4,710 jobs).
The exact shared-definition diff and original completion timestamp below
remain valid. No public theorem assumption changed during this resumption.

[observed] Vendor milestone: `2026-10-26T09:08:44Z` (successful targeted build,
with wall-clock recording immediately afterwards). `V2.Prep.VendorSource`
closes `vendor_ident_source`, `vendor_prepared_rows`, and `vendor_call_sites`.
There is no remaining vendor admission/preparation/CallSites hypothesis.
The unchanged original VendorPre and caller inputs are retained. The proof
uses S3's `vendor_before` and `vendor_call_prep`, plus source control-tail
certificates, actual return-expression provenance and allocation freshness.

[observed] Root source/byte-site milestone: `2026-10-26T09:25:57Z`.
`root_frozen` transports the original completed S3 execution to the local
continuation convention without changing any scalar state, memory, initialized
bit, access trace or caller input. All root/scan `at` and scan `punct` sites
now construct complete original prepared pairs and policies unconditionally
from Sync; `ByteRows` builds (4,055 jobs). Root/scan resource provenance for
other callees remains open.

## Third-resumption one-hour checkpoint

[observed] Recorded `2026-10-26T09:50:30Z` (`date -u` in this command). Closed this run:
vendor's original source admission, complete prepared rows and CallSites;
root's scope-local frozen execution transported from S3; all root/scan at and
scan punctuation sites; source-only successful preparation and finite call
policies; scan emit's complete S3 commit-prefix checkpoint; scan admission from
S3's post-indentation ScanBoundary; scan range/template admission and template
write containment from the existing ScanInvariant. These closed modules pass
targeted builds; final EOF work is still in progress at this checkpoint.

[observed] Full scan/root CallSites remain conditional on nine source-only
resource rows: root trimmed/declaration/scan/emit; scan vendor/ident/number/
template/emit (`RootSourceResources`, `ScanSourceResources`). Their assemblies
construct the actual preparations, repaired EntryPairs, caller policies,
footprints, checked returns and resumed Sync. Vendor has no source row left;
`lite_vendor_refines_of_internal` takes only the other lane's InternalReplay.
No canonical headline assumption or forbidden file changed.

[inferred] Revised aggregate remaining estimate: 3–6 lane-hours for global
source-resource provenance across scan/root routes and integration. Continue
proving until 11:04:23 UTC; do not stop at this estimate. Current work:
final EOF emission, uniquely outside every root loop, reusing S3's EOF prefix.

## Final EOF source milestone

[observed] At `2026-10-26T10:05:08Z`, `RootEofSource` and `RootEmitRows`
build (4,479 / 4,480 jobs). `root_final_emit_source` discharges the final
EOF emit's original admission from RootPre and a same-frame reachable source
call alone, including a proof excluding that site on the suppressed EOF
branch. `root_final_emit_prepared_site` constructs the full prepared pair
from Sync; no extra admission premise. `RootOtherEmitResources` removes this
closed site from the residual root emit row. `root_call_sites_of_other_emit`
is the resulting exact assembly. Its other four premises remain explicit.

[inferred] Proof choice: extend the finite tail certificate to support loop
break/continue before a target outside every loop. A paired FlowTasks invariant
handles real loop exits. Match actual source prefixes against S3's existing
EOF gate and enabled scalar/dedent prefix, rather than normalize the function.

## Source-checkpoint milestone

[observed] Recorded `2026-10-26T10:43:36Z` (`date -u` after successful
`RootScanSource` build). All six root emit occurrences now have complete
original source admission constructors: snapshot fallback, indentation push,
indentation pop, structural newline, EOF dedents and final EOF. Only final
EOF has its global source reachability row closed. The other five checkpoint
constructors take the existing S3 stage invariants; their global provenance
remains open. `RootEmitOccurrences` proves these are the exact six frozen
occurrences, including sites and argument temporaries. No finite source
classification is assumed.

[observed] Additional constructors now built: root trim's physical search and
argument prefix; declaration's actual short-circuit argument arm; root scan's
post-indentation resets and clean-code routing; scan vendor/identifier argument
prefixes; the numeric loops and their derived NumberSlice; template scratch
argument prefix; scan commit-to-emit prefix. Scan template destinations and
their distinctness are derived from the source call policy.

[observed] `root_eof_dedent_enabled` proves that every reachable repeated EOF
dedent call is after the original EOF gate on its enabled branch. It does not
claim the per-iteration resource row is closed. `scan_emit_source_row` reduces
that scan row to `ScanEmitOrigins` (S3 Candidate provenance).
`root_scan_source_row_of_origins` reduces root scan admission to
`RootScanOrigins` (S3 clean post-indentation LineContext provenance). Both are
source-only covers with original entry predicates and actual source prefixes.

[inferred] Additional proof choice: preserve the allocator counter on scalar
argument prefixes. `allocating_calls_same_no_allocation_epoch` proves an
actually reached allocating call equals the constructed checkpoint whenever
that prefix has not allocated a cell. `EpochAdmission` applies this to size,
scan, template and emit admissions. There is no step-budget, target execution
or strengthened public-precondition hypothesis in this matching rule.

## Exact residual source rows

[observed] The assemblies remain `root_call_sites_of_resources` and
`scan_call_sites_of_resources` over the following `SourceSiteRow` fields
(`ResourceRows.lean` gives their complete quantified statements). Their only
common premises are the original caller precondition, an actual frozen source
prefix, the original frame/callers, and the actual pending named call. There
is no target, prepared pair, resumed state or callee execution premise.

| Open row | Exact result at the actual source call | Existing reduction | Remaining estimate [inferred] |
| --- | --- | --- | --- |
| RootSourceResources.trimmed | SizeSiteFacts .trim fn_935 [] | root_trim_checkpoint | 30–60 min |
| RootSourceResources.declaration | SizeSiteFacts .declaration fn_935 [] | root_declaration_checkpoint + epoch matching | 30–60 min |
| RootSourceResources.scan | ScanSiteFacts | RootScanOrigins / root_scan_source_row_of_origins | 30–60 min |
| RootSourceResources.emit | EmitSiteFacts .root, rootWrites | final EOF closed; five RootEmitSourceRow cases, all with S3 checkpoints | 60–120 min |
| ScanSourceResources.vendor | SizeSiteFacts .vendor fn_934 scanMutable | scan_endpoint_checkpoint .vendor + epoch matching | 20–40 min |
| ScanSourceResources.ident | SizeSiteFacts .ident fn_934 scanMutable | scan_endpoint_checkpoint .ident + epoch matching | 20–40 min |
| ScanSourceResources.number | SizeSiteFacts .number fn_934 scanMutable | scan_number_checkpoint derives NumberSlice | 40–75 min |
| ScanSourceResources.template | TemplateSiteFacts, scanWritesFor | scan_template_checkpoint + epoch matching | 25–50 min |
| ScanSourceResources.emit | EmitSiteFacts .scan, scanWritesFor | ScanEmitOrigins / scan_emit_source_row | 30–60 min |

[inferred] Aggregate remaining estimate is still 3–6 lane-hours: these
per-row estimates overlap because the outer root/scan loop coverage, current
activation tracking and route provenance should be shared. The work remaining
is global S3 context coverage, not another entry interface repair.

[observed] Vendor has no source admission row remaining. Exact assembly
substitution: `vendor_call_sites interface atLookup identLookup`; for the
literal program use `vendor_call_sites Lite.interface Lite.at_exact
Lite.ident_exact`. `lite_vendor_refines_of_internal` consumes only the
concurrent lane's InternalReplay. The original caller inputs are unchanged.

## Final preparation and assembly additions

[observed] At `2026-10-26T10:58:20Z`, the final source assemblies built
(4,512 jobs). `VendorClosed.lite_vendor_prepared_rows` and
`VendorClosed.lite_vendor_call_sites` are closed literal-program rows with no
extra hypotheses. `lite_vendor_refines_of_ordinary_source` plugs directly into
the concurrent lane's `OrdinarySources` result; no forbidden file was edited.

[observed] `RootFirstTrim` builds: from the unchanged RootPre and nonempty
input, it constructs a real first trim source checkpoint, its Source/LiveFrame
resources, the actual original prepared callee satisfying TrimmedPre, and the
full target PreparedSiteData whenever Sync reaches that checkpoint. This closes
the first-trim sub-row, not the repeated trimmed source row in the table.

[observed] The best complete conditional assembly is now
`SourceAssembly.root_call_sites_of_origins` over trimmed/declaration source
rows, RootScanOrigins and the five RootEmitContextOrigins cases. The latter
use only the named original S3 stage contexts and an actual unchanged-allocator
source prefix; all six root emit admission constructors are proved.
`SourceAssembly.scan_call_sites_of_emit_origins` consumes four scalar/template
source rows and ScanEmitOrigins. `lite_prepared_rows_of_resources` and
`lite_call_sites_of_resources` provide the three-row literal-program assemblies;
vendor is supplied internally, with no remaining vendor source premise.

[observed] Targets 2 and 3 remain incomplete globally for scan/root. The
canonical public theorem assumptions, original caller inputs, frozen IR, S3
and forbidden concurrent-lane sources are unchanged. No stage, stash or commit.

## Files for the orchestrator

[observed] The 100 untracked Lean modules under `V2/Prep/` contain the 49
recovered modules and 51 modules added in this resumption. The audit imports
every one except itself. All source files remain below the 1,500-line cap.
Tracked changes (the shared repair and its downstream fixes were recovered):

- `validator-s4shape/S4Shape/Callee/Axioms.lean`
- `validator-s4shape/S4Shape/Callee/CPREP-NOTES.md`
- `validator-s4shape/S4Shape/Callee/PrepAxioms.lean`
- `validator-s4shape/S4Shape/Callee/PrepCallerBounds.lean`
- `validator-s4shape/S4Shape/Callee/PrepCallerTransport.lean`
- `validator-s4shape/S4Shape/Callee/PrepObstruction.lean`
- `validator-s4shape/S4Shape/Callee/PrepRootSites.lean`
- `validator-s4shape/S4Shape/Callee/PrepRoots.lean`
- `validator-s4shape/S4Shape/Callee/PrepScanObstruction.lean`
- `validator-s4shape/S4Shape/Callee/PrepSites.lean`
- `validator-s4shape/S4Shape/Callee/RootCells.lean`
- `validator-s4shape/S4Shape/Cells.lean`
- `validator-s4shape/S4Shape/Local.lean`
- `validator-s4shape/S4Shape/V2/Entry.lean`
- `validator-s4shape/S4Shape/V2/Hash.lean`
- `validator-s4shape/S4Shape/V2/Root/ProgressObstruction.lean`
- `validator-s4shape/S4Shape/V2/RootMemory/Entry.lean`

[observed] Exact untracked Prep module manifest:

- `validator-s4shape/S4Shape/V2/Prep/Activation.lean`
- `validator-s4shape/S4Shape/V2/Prep/AfterTarget.lean`
- `validator-s4shape/S4Shape/V2/Prep/AllocationCuts.lean`
- `validator-s4shape/S4Shape/V2/Prep/Assemblies.lean`
- `validator-s4shape/S4Shape/V2/Prep/AtEntry.lean`
- `validator-s4shape/S4Shape/V2/Prep/AtSource.lean`
- `validator-s4shape/S4Shape/V2/Prep/AugmentSites.lean`
- `validator-s4shape/S4Shape/V2/Prep/Axioms.lean`
- `validator-s4shape/S4Shape/V2/Prep/BorrowedSites.lean`
- `validator-s4shape/S4Shape/V2/Prep/Borrows.lean`
- `validator-s4shape/S4Shape/V2/Prep/ByteRows.lean`
- `validator-s4shape/S4Shape/V2/Prep/ByteSites.lean`
- `validator-s4shape/S4Shape/V2/Prep/CallOccurrences.lean`
- `validator-s4shape/S4Shape/V2/Prep/CallShapes.lean`
- `validator-s4shape/S4Shape/V2/Prep/CellMap.lean`
- `validator-s4shape/S4Shape/V2/Prep/DeclarationCall.lean`
- `validator-s4shape/S4Shape/V2/Prep/DeclarationEntry.lean`
- `validator-s4shape/S4Shape/V2/Prep/EmitCall.lean`
- `validator-s4shape/S4Shape/V2/Prep/EmitEntry.lean`
- `validator-s4shape/S4Shape/V2/Prep/EmitParent.lean`
- `validator-s4shape/S4Shape/V2/Prep/EmitPolicy.lean`
- `validator-s4shape/S4Shape/V2/Prep/EmitReady.lean`
- `validator-s4shape/S4Shape/V2/Prep/EndpointCall.lean`
- `validator-s4shape/S4Shape/V2/Prep/EofScalar.lean`
- `validator-s4shape/S4Shape/V2/Prep/EpochAdmission.lean`
- `validator-s4shape/S4Shape/V2/Prep/FlowAfterTarget.lean`
- `validator-s4shape/S4Shape/V2/Prep/FlowSyntax.lean`
- `validator-s4shape/S4Shape/V2/Prep/FlowTailSyntax.lean`
- `validator-s4shape/S4Shape/V2/Prep/Footprints.lean`
- `validator-s4shape/S4Shape/V2/Prep/HeadSyntax.lean`
- `validator-s4shape/S4Shape/V2/Prep/IdentCall.lean`
- `validator-s4shape/S4Shape/V2/Prep/IdentEntry.lean`
- `validator-s4shape/S4Shape/V2/Prep/Inputs.lean`
- `validator-s4shape/S4Shape/V2/Prep/InvariantSites.lean`
- `validator-s4shape/S4Shape/V2/Prep/Lookups.lean`
- `validator-s4shape/S4Shape/V2/Prep/NumberCall.lean`
- `validator-s4shape/S4Shape/V2/Prep/NumberEntry.lean`
- `validator-s4shape/S4Shape/V2/Prep/OuterSteps.lean`
- `validator-s4shape/S4Shape/V2/Prep/OuterSuffix.lean`
- `validator-s4shape/S4Shape/V2/Prep/PolicySyntax.lean`
- `validator-s4shape/S4Shape/V2/Prep/PunctEntry.lean`
- `validator-s4shape/S4Shape/V2/Prep/PunctSource.lean`
- `validator-s4shape/S4Shape/V2/Prep/Readonly.lean`
- `validator-s4shape/S4Shape/V2/Prep/ResourceRows.lean`
- `validator-s4shape/S4Shape/V2/Prep/Resources.lean`
- `validator-s4shape/S4Shape/V2/Prep/ReturnSyntax.lean`
- `validator-s4shape/S4Shape/V2/Prep/RootDeclarationCheckpoint.lean`
- `validator-s4shape/S4Shape/V2/Prep/RootEmitCurrent.lean`
- `validator-s4shape/S4Shape/V2/Prep/RootEmitOccurrences.lean`
- `validator-s4shape/S4Shape/V2/Prep/RootEmitOrigins.lean`
- `validator-s4shape/S4Shape/V2/Prep/RootEmitRows.lean`
- `validator-s4shape/S4Shape/V2/Prep/RootEofCheckpoint.lean`
- `validator-s4shape/S4Shape/V2/Prep/RootEofDedentCheckpoint.lean`
- `validator-s4shape/S4Shape/V2/Prep/RootEofDedentSource.lean`
- `validator-s4shape/S4Shape/V2/Prep/RootEofGate.lean`
- `validator-s4shape/S4Shape/V2/Prep/RootEofSource.lean`
- `validator-s4shape/S4Shape/V2/Prep/RootEofSyntax.lean`
- `validator-s4shape/S4Shape/V2/Prep/RootFirstTrim.lean`
- `validator-s4shape/S4Shape/V2/Prep/RootFrozen.lean`
- `validator-s4shape/S4Shape/V2/Prep/RootNewlineCheckpoint.lean`
- `validator-s4shape/S4Shape/V2/Prep/RootPopEmitCheckpoint.lean`
- `validator-s4shape/S4Shape/V2/Prep/RootPushEmitCheckpoint.lean`
- `validator-s4shape/S4Shape/V2/Prep/RootResources.lean`
- `validator-s4shape/S4Shape/V2/Prep/RootScalar.lean`
- `validator-s4shape/S4Shape/V2/Prep/RootScanBoundary.lean`
- `validator-s4shape/S4Shape/V2/Prep/RootScanCheckpoint.lean`
- `validator-s4shape/S4Shape/V2/Prep/RootScanSource.lean`
- `validator-s4shape/S4Shape/V2/Prep/RootSnapshotEmitCheckpoint.lean`
- `validator-s4shape/S4Shape/V2/Prep/RootTrimCheckpoint.lean`
- `validator-s4shape/S4Shape/V2/Prep/ScalarEntry.lean`
- `validator-s4shape/S4Shape/V2/Prep/ScanCall.lean`
- `validator-s4shape/S4Shape/V2/Prep/ScanEmitCheckpoint.lean`
- `validator-s4shape/S4Shape/V2/Prep/ScanEmitSource.lean`
- `validator-s4shape/S4Shape/V2/Prep/ScanEndpointCheckpoint.lean`
- `validator-s4shape/S4Shape/V2/Prep/ScanEntry.lean`
- `validator-s4shape/S4Shape/V2/Prep/ScanNumberCheckpoint.lean`
- `validator-s4shape/S4Shape/V2/Prep/ScanPolicy.lean`
- `validator-s4shape/S4Shape/V2/Prep/ScanTemplateCheckpoint.lean`
- `validator-s4shape/S4Shape/V2/Prep/ScopeInvariant.lean`
- `validator-s4shape/S4Shape/V2/Prep/SiteData.lean`
- `validator-s4shape/S4Shape/V2/Prep/SizeSites.lean`
- `validator-s4shape/S4Shape/V2/Prep/Source.lean`
- `validator-s4shape/S4Shape/V2/Prep/SourceAssembly.lean`
- `validator-s4shape/S4Shape/V2/Prep/SourceByteRows.lean`
- `validator-s4shape/S4Shape/V2/Prep/SourceFamilies.lean`
- `validator-s4shape/S4Shape/V2/Prep/SourcePrepared.lean`
- `validator-s4shape/S4Shape/V2/Prep/SourceSyntax.lean`
- `validator-s4shape/S4Shape/V2/Prep/Syntax.lean`
- `validator-s4shape/S4Shape/V2/Prep/TailSyntax.lean`
- `validator-s4shape/S4Shape/V2/Prep/TemplateCall.lean`
- `validator-s4shape/S4Shape/V2/Prep/TemplateEntry.lean`
- `validator-s4shape/S4Shape/V2/Prep/TrimCall.lean`
- `validator-s4shape/S4Shape/V2/Prep/TrimEntry.lean`
- `validator-s4shape/S4Shape/V2/Prep/VendorClosed.lean`
- `validator-s4shape/S4Shape/V2/Prep/VendorEntry.lean`
- `validator-s4shape/S4Shape/V2/Prep/VendorPrefix.lean`
- `validator-s4shape/S4Shape/V2/Prep/VendorSites.lean`
- `validator-s4shape/S4Shape/V2/Prep/VendorSource.lean`
- `validator-s4shape/S4Shape/V2/Prep/VendorSyntax.lean`
- `validator-s4shape/S4Shape/V2/Prep/WritingSites.lean`

## Proof cutoff

[observed] Last proof build completed at `2026-10-26T11:03:40Z`, within the
11:04:23 cutoff. The final addition, `root_first_trim_callee_reachable`, proves
a real source path into the original TrimmedPre callee from RootPre and
nonempty input. Final exhaustive verification began `2026-10-26T11:04:16Z`.

[observed] Pre-final direct audit: 99 Prep modules, 1,155 theorem cones,
465 definition cones, zero admissions, permitted axioms only; the plain command
exited 0. The `/usr/bin/time -l` wrapper had exited 1 after the same successful
Lean output because this sandbox denies `sysctl kern.clockrate`; no RSS peak
is claimed. The plain audit is rerun after the last theorem below.

[observed] Pre-final file/fence checks: 100 Prep files, maximum 276 lines; all
have LLP references. The sole trailing whitespace was in recovered NumberCall
and has been removed. There are 17 tracked modifications, no forbidden
filenames, and no diff in validator/ or frozen showcase/lexer/fragment/ir/.
HEAD remains 8e99e8bf. No staging or commit was performed.

## Final verification

[observed] All Lean commands use `LEAN_NUM_THREADS=1`; direct audits use
`-M 30000`, as do the package build arguments. Only one lake/Lean command
runs at a time. Final commands and results:

| Command / directory | Result |
| --- | --- |
| Python conversion of every `S4Shape/V2/**/*.lean` and `S4Shape/Callee/**/*.lean` to module names, passed as separate arguments to `lake build ... --log-level=error` in validator-s4shape | PASS: 520 modules, 4,904 jobs; 11:04:15–11:04:25 UTC. Exact names: raw/cprep-all-modules-final.txt |
| `lake build --log-level=error` in validator-s4shape | PASS: 4,710 jobs, default package audit target |
| `lake env lean -M 30000 S4Shape/V2/Axioms.lean` | PASS: 79 result cones, 27 encoding blocks, zero admissions; original 5 semantic row families remain explicit |
| `lake env lean -M 30000 S4Shape/V2/Prep/Axioms.lean` | PASS: 99 imported Prep modules, 1,156 theorem cones, 465 definition cones; zero admissions; standard three axioms only |
| `lake env lean -M 30000 S4Shape/Callee/PrepAxioms.lean` | PASS: 16 shared-repair modules, 137 theorem cones, 27 definition cones; zero admissions; standard three axioms only |
| `lake build --log-level=error` in validator | PASS: 4,394 jobs |
| `lake env lean -M 30000 Validator/S3/Axioms.lean` in validator | PASS: zero admissions, 26,632 reachable declarations, 127 owned declarations, 1,501 kernel-audited Lean sources; no project overrides |
| `npm run check` at repository root | PASS: 7 caps categories, 22/22 caps regressions, issue format, 127 LLP docs / 3,172 refs / 5,081 tracked files; zero errors or unchecked references |
| `git diff --check` | PASS |
| Python file/fence check and `git diff --exit-code -- validator showcase/lexer/fragment/ir` | PASS: 100 Prep files, maximum 276 lines, LLP references and whitespace; 17 tracked modifications; frozen IR, S3, forbidden concurrent-lane files and index unchanged |

[observed] The pre-final timing-wrapper command (`/usr/bin/time -l env
LEAN_NUM_THREADS=1 lake env lean -M 30000 S4Shape/V2/Prep/Axioms.lean`)
reported the successful audit but exited 1 because sandboxed sysctl is denied.
The plain command above subsequently exited 0. Transient proof-development
compilation errors were repaired; the exhaustive final build includes every
module. No proof failure is left.

[observed] Detailed final outputs are the ignored `raw/cprep-*-final.log`
files in validator-s4shape. The 100 Prep files remain untracked because this
lane is forbidden to stage; npm checks only tracked files. The orchestrator
must rerun npm checks after adding them. No commit or staging operation.

[inferred] Scope decisions beyond the brief: use finite source head/tail and
call-occurrence certificates; preserve the original root continuation through
outerSuffix; preserve allocator equality for scalar checkpoint matching; expose
existing S3 context provenance as explicit smaller source rows. The recovered
Hash change creates its ignored output directory before export. None changes
the public theorem assumptions, original caller inputs, frozen program or S3.

[observed] Handoff end: `2026-10-26 11:12:00 UTC` (`date -u`). Final npm rerun
passed all checks in 4.31 seconds. No commit, staging, forbidden-source change
or unresolved build/audit failure. Scan/root source provenance rows remain open
as listed above.

---

# Second capacity-error resumption

[observed] Restart: `2026-10-26T07:48:25Z` (`date -u`). All 21 surviving
untracked `V2/Prep/` modules were read and recovered. Proving stops at
10:03:25 UTC; final deadline is 10:18:25 UTC.

[observed] Target 1 revalidated at `2026-10-26T07:50:42Z`: exhaustive
module-name conversion builds all 441 V2/Callee modules (4,825 jobs); default
build and package audit pass (4,710 jobs). The recovered PunctEntry helper
needed explicit argument binders, proof-local existential elimination, and
finite buffer-parameter exclusion. No shared interface or public theorem
assumption changed during this resumption. The exact shared-definition diff
and original completion timestamp below remain valid.

---

# Capacity-error resumption

[observed] Resumed at `2026-10-26 07:13:35 UTC` (`date -u`). The service
capacity error, rather than a proof failure, ended the previous session.
Recovered all six untracked `V2/Prep/` modules and all shared tracked edits.
The restarted deadline is 09:43:35 UTC; proving stops at 09:28:35 UTC.

[observed] Target 1 revalidated at `2026-10-26 07:17:07 UTC`: exhaustive
`LEAN_NUM_THREADS=1 lake build <all V2/Callee module names> --log-level=error`
passes 426 modules / 4,810 jobs, including all recovered modules. The default
`lake build --log-level=error` passes 4,710 jobs and its package audit.
The original target-1 completion timestamp and exact shared diff below remain
valid. Public theorem assumptions and forbidden lane files are unchanged.

---

# Round 2: shared entry repair and prepared call rows

[observed] Round-2 start: `2026-10-26 06:14:30 UTC` (`date -u`), clean
worktree at the supplied merged baseline. The round-1 notes below are historical.

[observed] Applied `llp-orient` and `style`; read the round-1 handoff first,
repository rules/scope, root LLP and foundation/current. Foundation is empty.
Governing context: LLP 0002.003 §§11.5, 11.7, 11.8; main's
`llp/0002.003.001-s4-search-record.research.md` §3 decision 11; SEARCH/LOWERING;
V2 SPLIT/FACTS/S4SHAPE-REPORT. No documentation hand-off is required.

[inferred] Orchestrator decision 11 and this lane's brief authorize the two
shared repairs. The canonical `Refines lexerS3 shapeImage.toArtifact` target,
public theorem assumptions, frozen IR and S3 stay fixed. No subagent, remote
operation, staging or commit is authorized or used.

[observed] Exact shared-definition diff (`S4Shape/Local.lean`):

```diff
-      owns b.cell ∧ owns b.root ∧ rename b.cell = e.cell ∧ rename b.root = e.root
+      owns b.cell ∧ rename b.cell = e.cell
-    (∃ name ∈ inoutNames fn, ∃ b, c.frame.binding name = .ok b ∧ (b.cell = cell ∨ b.root = cell))
+    (∃ name ∈ inoutNames fn, ∃ b, c.frame.binding name = .ok b ∧ b.cell = cell)
+  variantCallerBounds : ∀ caller ∈ d.callers, ∀ b ∈ caller.frame.bindings,
+    b.cell < d.state.nextCell
```

[observed] `AliasEqual` is unchanged. Root/cell-coincidence negative lemmas in
RootCells/PrepObstruction/PrepScanObstruction/PrepRootSites are retired.
Root alias partitions remain proved. Future-cell padding no longer transports
EntryPair or Invocation: `no_entryPair_padCallers` states its exclusion, and
`variant_caller_bounds_at_sync` carries the new bound through monotone Effect.
Root entry proves the new field vacuously; entry transports preserve it.

[observed] **Target 1 complete: `2026-10-26 06:54:30 UTC`** (`date -u` in the same
command). Exhaustive module-name conversion and `lake build` passed all 420
V2/Callee modules (4,804 jobs). The default build passed (4,710 jobs),
`lake build S4Shape.Callee.PrepAxioms --log-level=error` passed (4,003 jobs),
and direct `lake env lean -M 30000 S4Shape/Callee/PrepAxioms.lean` passed:
16 modules, 137 theorem cones, 27 definition cones, zero admissions and only
`propext`, `Classical.choice`, `Quot.sound`. The exhaustive build includes
Callee.Axioms, Round2Axioms and the default V2 package audit/type pins.
Target 2 starts only after this completed verification.

[observed] The first exhaustive build's sole failure was the pre-existing
V2.Hash export's missing ignored `raw/` directory in this reset worktree.
[inferred] Make that export create its own output directory before writing;
its serialization/word checks are unchanged. The exhaustive rerun passed.
One earlier build command from repository root failed for lack of a lakefile;
it was immediately rerun in the sibling package. `ps` is unavailable under the
sandbox; libproc samples of this lane's active Lean child included 8.028 GiB
and 5.632 GiB RSS. These are samples, not a claimed process peak. All Lean
commands use `LEAN_NUM_THREADS=1` and the package's 30,000 MB heap limit.

---

# sc-s4cprep: prepared calls and call cuts

[observed] Start: `2026-10-26 04:09:48 UTC` (`date -u`). The lane starts at
`df8196a7`. All delivered files are new and live under `S4Shape/Callee/`.
`Sync.lean`, `SyncSteps.lean`, `Memory.lean`, `Replay.lean`, the frozen IR,
shared relations, V2 sources, package targets and S3 sources are unchanged.
No staging or commit was performed.

[inferred] **Partial delivery using the brief's obstruction fallback.** The
original unconditional `CallSites` row is not closed. There are two precise
entry-interface obstructions, including the requested root/cell obstruction.
The scope-local budget is closed. Checked returns, scalar/public alignment,
reachability, storage and caller Effects are assembled from entry-time facts;
the final remaining row contains preparation and finite policies, not a target
caller execution or a call-budget hypothesis.

## Governing context

[observed] Read `CALLEE-NOTES.md`, repository rules/scope, the root LLP,
foundation/current, LLP 0002.003 §§11.5, 11.7, 11.8, SEARCH/LOWERING, and the
current V2 SPLIT/FACTS/S4SHAPE-REPORT. Foundation is empty. Applied `llp-orient`
and `style`; no panel, orchestrator skill, subagent, remote command, held-out
input or measurement run was used. The canonical target remains refinement
of frozen `lexerS3`; no whole shape-refinement claim is made.

## What is proved

[observed] `PrepRoots.lean` transports `FrameReady`, `EntryPair`, `Effect` and
`Sync` through an injective bounded relabeling of private roots for a parent
without inout parameters. Cells, scalar reads and public bytes are retained.
`sync_normalize_private_root` in `PrepObstruction.lean` explicitly normalizes
one private root to its field cell by a transposition. This produces a different
admissible target invocation; it does not identify that invocation with the
actual original caller or silently change `PreparedPair`.

[observed] `PrepScanObstruction.lean` proves
`frozen_root_state_coincides` directly from the original `RootPre`/raw entry
and unchanged frame. `root_scan_preparation_obstruction` uses S3's
`scan_call_prepared`: relabel a target root to another field cell, retain
parent `Sync`, and **both calls still prepare successfully**, while the
original scan `PreparedPair` becomes impossible. Its premises are the
existing local live/source/token/bundle/argument facts at the actual pending
scan site, not a failed preparation or malformed-target premise.
`PrepRootSites.no_root_callSites_of_scan_mismatch` rules out every alternative
index in the existing `Lite.rootCallees` family at that cut.

[observed] `PrepCallerBounds.lean` proves a second, independent transport:
append a target-only binding at a future cell to suspended target caller
frames. The original parent `EntryPair` and `Sync` still hold.
`PrepCallerTransport.prepareCall_padCallers` proves actual preparation is
preserved, including all checks and allocation. Its
`at_preparation_caller_bound_obstruction` specializes to the real six-local
`atCallee`: if a target suspended caller exists, padding at the current
allocation counter preserves successful `at` preparation but makes the nested
original `PreparedPair` impossible by its `variantPrivateFresh` clause.
These are exact conditional obstruction theorems over actual prepared cuts;
no concrete whole-lexer counterexample or failure of program refinement is
claimed.

[observed] `PrepScope.lean` proves allocation-counter monotonicity and that a
returned activation with an old directly owned cell cannot be recreated by
fresh allocation. `PrepBudget.call_bound_of_localStop` derives
`n + 2 ≤ budget` for any prepared callee's frozen returned segment from the
actual enclosing `LocalStop` suffix and parent `Sync`. Vendor and scan's
activation witnesses are closed (`vendor_oldActivation`,
`scan_oldActivation`); root also has an instance. No confinement or budget
sub-row remains for these scope-local cuts.

[observed] `frozen_return_of_localStop` derives checked source return success
from that same frozen suffix. `PrepReturn.lean` constructs checked target
return success and scalar equality through actual `assignValues`, using
equal result types and the prepared caller-cell map correspondence.
`caller_reads_of_exit` uses the original `ExitPair`'s mapped cells, including
mutated inouts. Public memory/initialization equality survives both returns.

[observed] `PrepEffects.lean` lifts a callee's actual `Effect` to its caller
from footprint inclusion and `ReadonlyPolicy`, an entry-time statement that
each read-only parent formal is outside the callee or forwarded to a read-only
formal, and is not a return destination. `PrepStorage.lean` derives every
storage premise directly from successful preparation and existing parent
`Sync`, reusing S3 argument-alias preservation. `PrepReadonly.lean` closes the
policy for no-inout callees once the finite return-destination exclusion is
given. No ordinary/non-call replay obligation was proved.

[observed] `PrepInput.lean` recovers current `SameCaller`, input contracts and
initialized pools from public equality and a writable-region footprint.
`PrepEntry.preparedPair_of_entries` constructs the actual `PreparedPair` from
the two real `CallSetup`s, the frozen callee's **original** precondition and
the original callee `EntryPair`. It derives caller/input metadata and inherited
constant descriptors/bytes/initialization; these are not extra admission rows.
It does not manufacture the obstructed `EntryPair` or prove every frozen
call-site resource precondition.

[observed] `PrepResume.sync_resume_of_exit` assembles restored control,
scalar/public alignment, frozen reachability and both accumulated parent
Effects. `PrepSites.resumeAligned_of_prepared_policy` proves the full original
`ResumeAligned`, including both checked returns and its budget, from an actual
prepared pair, caller-map correspondence, equal result types, a nonempty
common continuation and the entry-time policies/footprint inclusion.

## Exact assembly and remaining rows

[observed] The main assembly is:

```lean
theorem call_sites_of_family_of_prep_rows
    (q : Program) (caller : Function) (P : EntryInput → Config → Prop)
    (writes : EntryInput → Config → Addr → Prop) (mutable : List Name)
    (old : ∀ i : Invocation q caller caller P,
      OldActivation lexerS3 i.frozen.frame i.frozen.state.nextCell)
    (ι : Type) (family : ι → Row) (allowed : ι → Prop)
    (rows : PreparedSiteRows q caller P writes mutable ι family allowed) :
    CallSites q ⟨caller,caller,P,writes,mutable⟩ (Sync writes mutable) ι family allowed
```

[observed] `PreparedSiteRows` quantifies only a parent invocation/current
`Sync` pair and a frozen `CallHead`. It supplies an allowed family member,
the real `PreparedPair` with unchanged `af,av`, `CallerCellsAligned`, equal
result types, a nonempty common continuation, the two `ReadonlyPolicy`s and
callee-write inclusion in the parent footprint. It has no frozen-suffix,
budget, returned-segment, completed target execution or `ResumeAligned`
premise. The scalar caller-map condition is stronger than merely naming a
cell map: it ties each suspended parent binding by name to its target cell.

[observed] Direct replacements in an assembly, once those entry rows exist:

```lean
vendor_call_sites_of_prep_rows vendorPreparedRows
scan_call_sites_of_prep_rows ι family allowed scanPreparedRows
root_call_sites_of_prep_rows ι family allowed rootPreparedRows
```

[observed] `unchanged_refines_of_prep_rows` consumes those smaller rows plus
the family's refinements and the other lane's unchanged `InternalReplay`.
The root specialization above is the requested local `CallSites`/`Sync`
interface; it does not discharge the separate arbitrary-`R`
`Lite.RootRows.sites : TerminalCallSites ... R` interface. No existing V2
semantic residual parameter has been removed by this lane alone.

[inferred] Residual work and estimates after the shared interface is repaired:

| Named residual | Exact content | Estimate |
|---|---|---:|
| Prepared entry | Real source/target `CallSetup`; source row `.pre i.af baseF`; original `EntryPair`; unchanged `af,av` | 45–90 min for reusable scalar/borrowed construction |
| `CallerCellsAligned` | For each named parent binding pair, `setup.entry.entries.cells.rename b.cell = e.cell` | 20–40 min alongside that construction |
| Frozen admission | Extract each helper's existing S3 resource precondition at reachable vendor/scan/root calls | 45–120 min; vendor first |
| Continuation/results | Equal callee result types; common task tail is nonempty | 10–25 min; finite shape facts |
| Policies/footprint | `ReadonlyPolicy` on both sides and callee-write inclusion; no-inout helper policy already reduced to destination exclusion | 20–45 min |
| Integration | Supply the smaller rows to the closed assemblies and audit | 15–30 min |

[inferred] These overlap; revised aggregate estimate is about 2.5–5 additional
lane-hours after the shared changes, rather than six independent whole-function
proofs. Ordinary replay belongs to sc-s4callee and is not included here.

## Interface requests

[inferred] **1. Separate root identities from scalar-cell ownership in the
shared `CellMap`.** The smallest proposed change is to make its `inouts`
field require only `owns b.cell` and `rename b.cell = e.cell`, and remove
`b.root = cell` from `publicOnly`. Retain `AliasEqual` for root partitions;
if a root-renaming witness is desired, give it its own map without scalar
`values`/cell-coincidence obligations. `FragmentV1Exec.lean` uses roots for
reservation/complete-root checks, and cells for scalar storage. The current
single map forces an extra cross-kind equality absent from both execution
and the parent relation. No stronger public root-entry assumption was added.

[inferred] **2. Bound all suspended target caller cells at paired entry.** Add
the following field to shared `EntryPair` (or an equivalent invariant):

```lean
variantCallerBounds : ∀ caller ∈ d.callers, ∀ b ∈ caller.frame.bindings,
  b.cell < d.state.nextCell
```

[observed] The source counterpart already follows from `cells.callers` and
`cells.bounds`; the target counterpart does not, as the padding transport
proves. [inferred] This field is vacuous at root entry, persists under the
existing monotone `Effect`, and is inherited by actual nested preparation
from current-frame bounds and older-caller bounds. It does not require a
surjective scalar map or equal private caller cardinalities.

[observed] Neither shared change was applied. The negative root-map lemmas
characterize the current shared type and will need retirement or restatement
against that old type when request 1 is implemented. Positive call-cut/return
machinery has been kept independent of those negative root-map modules.
These requests are [inferred] proposals, not human-ratified design decisions.

## Decisions and verification

[inferred] Decisions beyond the brief: use a directly owned old cell as the
activation witness for the scope cut; derive source checked returns from the
actual suffix; express remaining resumption policies entirely at entry; audit
definition cones as well as theorem cones; investigate target-only caller
freshness after proving that the parent relation admits that transport.

[observed] This new worktree initially had no build artifacts. The first
targeted build began rebuilding base dependencies and was interrupted through
its recorded foreground session (exit 130). Existing local build artifacts
were copied with APFS clone copies from `sc-s4sp/validator/.lake/build` and
`sc-s4callee/validator-s4shape/.lake/build` into this worktree. No source or
cache in another worktree was written; no cache was deleted.

[observed] All Lean commands used `LEAN_NUM_THREADS=1`, foreground execution,
and the package's 30,000 MB heap limit. Development checks built each new
module individually; ordinary elaboration failures were fixed before the
audit. One command issued from repository root failed because there is no
root lakefile and was rerun in `validator-s4shape/`. A temporary `/tmp/`
`#check` probe found three unavailable library lemma names. None is a passing
verification claim or a package dependency.

[observed] Final verification ledger (job counts include cached dependencies):

| Command | Result |
|---|---|
| `LEAN_NUM_THREADS=1 lake build S4Shape.Callee.PrepAxioms --log-level=error`, `validator-s4shape/` | Pass, 4,002 jobs; all new modules |
| Foreground Python wrapper of `LEAN_NUM_THREADS=1 lake env lean -M 30000 S4Shape/Callee/PrepAxioms.lean`, same directory | Pass; 16 imported proof modules, 155 theorem cones, 29 definition cones; zero admissions; only `propext`, `Classical.choice`, `Quot.sound` |
| Direct audit resource measurement | Exit 0; final child PID 41462; 7.52 s; child peak RSS 1,652,326,400 bytes / 1.539 GiB. This measures that audit, not all earlier processes. |
| `LEAN_NUM_THREADS=1 lake build --log-level=error`, `validator-s4shape/` | Pass, 4,454 jobs; unchanged default V2 audit |
| Same default command, `validator/` | Pass, 4,394 jobs; unchanged S3 audit/literals |
| `npm run check`, repository root | Pass, 5.24 s; seven cap categories, 22/22 regressions, issues, 127 LLP docs / 2,987 refs / 4,895 files; zero errors/unchecked refs |
| Inline Python new-module inventory | Pass; 17 Lean modules, 1,926 lines, largest 185 lines; newline, whitespace, reference marker and source cap checks |
| `git diff --check`; scoped `git diff --exit-code` | Pass; forbidden/shared/frozen paths unchanged |

[observed] The repository gate inspects tracked files. Staging is forbidden,
so the new modules/report remain untracked; the orchestrator must rerun the
gate after adding them. Their actual Lean cones were independently audited.

[observed] Files created (all under `S4Shape/Callee/`): `PrepRoots.lean`,
`PrepObstruction.lean`, `PrepScanObstruction.lean`, `PrepRootSites.lean`,
`PrepCallerBounds.lean`, `PrepCallerTransport.lean`, `PrepScope.lean`,
`PrepBudget.lean`, `PrepReturn.lean`, `PrepResume.lean`, `PrepEffects.lean`,
`PrepStorage.lean`, `PrepReadonly.lean`, `PrepInput.lean`, `PrepEntry.lean`,
`PrepSites.lean`, `PrepAxioms.lean`, and this `CPREP-NOTES.md`.

[observed] Clock ledger: start `2026-10-26 04:09:48 UTC`; first full new-cone
audit and transition to verification `2026-10-26 04:56:53 UTC`. Import
isolation and final successful build: `2026-10-26 05:00:49 UTC`.
Semantic proof work had already stopped; no ordinary-step obligations were
proved. Final resource audit passed after that build (PID 41462, values in the ledger).

[observed] End (`date -u`): `2026-10-26 05:02:22 UTC`. This run finished before
the one-hour checkpoint; the closed/open assessment and revised estimate above
are its early checkpoint. Neither the one-hour nor two-hour milestone was
reached, so no later milestone timestamp is asserted. Work stopped early on
the proved shared-interface obstructions rather than strengthening an original
entry hypothesis silently. No staging or commit was performed.
