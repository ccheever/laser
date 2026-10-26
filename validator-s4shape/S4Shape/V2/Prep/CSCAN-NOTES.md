# Scan source coverage lane

[observed] **Current handoff:** all five source rows, literal scan sites,
unconditional V2-lite scan refinement, and unconditional V2 scan refinement
are closed. The latest `SitesClosed` assembly retains only the two independent
root rows. See "Second-resumption closure and handoff" below; earlier residual
tables are historical.

[inferred] Lane `sc-s4cscan`, following the orchestrator's brief and LLP
0002.003 §11.8. This brief is not a confirmed statement by ccheever.

[observed] Start (`date -u`): **2026-10-26 12:17:29 UTC**, clean worktree.
One-hour checkpoint: 13:17:29 UTC; proof cutoff: 14:32:29 UTC; deadline:
14:47:29 UTC. No subagent, staging, commit, remote command or frozen-source
edit is used.

[observed] Governing context read: CLAUDE/rules/scope, `llp-orient`, `style`,
root/foundation/current, LLP 0002.003 §§11.5/11.7/11.8, SEARCH/LOWERING,
V2 SPLIT/FACTS/S4SHAPE-REPORT, CPREP's residual/final preparation notes,
and ScanJoint round-2 notes. Foundation remains empty.

[observed] Milestone **13:15:48 UTC** (`date -u`): covered identifier routing
builds. The shared decreasing-loop, entry and return coverage proofs build;
comment exit, decimal routing, vendor/ident/punctuation routing and common
classification/emit/back-edge coverage all build. All five public source rows
are projections of one covered run. Their current remaining dependency is
quoted/template/color routing (`ScanCoverage.QuotedSource`). Work continues.

[observed] V2 vendor refinement and both nested number threshold call sites
are closed for the literal V2 program. The number sites also close for
V2-lite through one generic shared-interface theorem. Original caller inputs
and public contracts are unchanged.

[inferred] Decisions beyond the brief: enrich S3 finite paths with prefix
coverage; attach continuations only to the distinguished old activation;
reuse S3 checked fragments at an empty continuation and transport their exact
states back to the real continuation; use allocator monotonicity to exclude
allocating calls from scalar/read prefixes. These are proof constructions,
not changed language or machine semantics.

[observed] The new worktree lacked the promised warm `.lake` tree. The first
lane build began rebuilding dependencies and was interrupted. APFS copy-on-write
copies of the baseline `sc-s4sp` validator and shape caches were then installed
inside this worktree; no other worktree was written. `ps` is denied by this
sandbox, so no process RSS measurement is claimed. Lean retains the package's
30,000 MB heap cap; invocations are foreground and serial.

## One-hour checkpoint

[observed] **2026-10-26 13:17:59 UTC** (`date -u`; 1h00m30s elapsed).
Closed and built: generic coverage composition, unchanged-allocator prefixes,
activation-specific continuation transport, empty-continuation fragment
coverage, decreasing outer scan loop, initialization/return bound, comment
exit, complete decimal route, complete identifier/vendor/punctuation route,
and the common classification/emit/back edge. `source_ident`, `source_number`
and `resources_of_quoted` build in `ScanSourceAssembly` (4,556 jobs).
`SitesVendor` (4,059 jobs) and `SitesNumber` (4,627 jobs) close V2 vendor and
both nested number threshold sites; the latter also supplies V2-lite.

[observed] Open against target 1: `QuotedSource`, the single source-only
quoted/template/color route coverage row. It feeds the one common
`source_facts` theorem from which all five `ScanSourceResources` fields are
proved. String/color wrappers are being built; template call/continuation
coverage remains. Targets 1/2 are still conditional at this checkpoint.

[inferred] Revised estimate for this last scan route: 25–45 minutes, followed
by assembly/audits. V2's original six scan hypotheses reduce by the closed
vendor and nested number sites; `PreparedCalls`, `Decimal.NumberCalls`,
`Quoted.Template.CallSites` and `Quoted.Template.Calls` remain. Continue
proving through the 14:32:29 cutoff if any owned goal remains.

## Closed scan source rows

[observed] **2026-10-26 13:26:37 UTC** (clock read after build completion): `lake build S4Shape.V2.Prep.ScanClosed
--log-level=error` passes (4,561 jobs). All five fields of
`ScanCoverage.scan_source_resources` are unconditional. They share
`ScanCoverage.source_facts`, the covered S3 scan run and its strict
call-before-return bound. `literal_scan_call_sites` and
`literal_scan_prepared_rows` are unconditional.

[inferred] Assembly substitution: import `S4Shape.V2.Prep.ScanClosed` and use
`S4Shape.Callee.ScanCoverage.scan_source_resources` as the scan argument of
`lite_call_sites_of_resources` / `lite_prepared_rows_of_resources`. Use
`ScanCoverage.scan_call_sites interface lookups` for the conclusion of
`SourceAssembly.scan_call_sites_of_emit_origins`; this directly supplies the
same conclusion and does not require the stronger, unused existential
`ScanEmitOrigins` witness. No shared assembly or Root module was edited.

[observed] `lake build S4Shape.V2.ScanJoint.SitesAssembly --log-level=error`
passes (5,000 jobs). `Sites.scan_refines_of_remaining` and
`Sites.canonical_refines_of_remaining` remove `vendor` and `numberSites` from
the original six scan hypotheses. Root progress/memory remain owned by the
root lane. Work continues on the remaining template/caller obligations.

## Additional closed helper and V2 rows

[observed] **2026-10-26 13:51:53 UTC** (clock read): nested template sites
are closed for V2 and V2-lite. `ScanTemplateClosed.frame_source` derives the
actual scalar index/depth from successful source preparation, replays five
steps to frame's first guard to prove the index bound, then reuses S3's
`frame_exec`/`execStores_sound` access log. Cancellation against the full S3
template run puts its first write in `templateWrites`; slot alignment proves
the whole 16-byte slot is included. No template lexical model was rederived.

[observed] `ScanLiteClosed.literal_scan_refines` is unconditional, including
all nested number/template sites, vendor, emit and ident refinements.
`literal_root_refines_of_resources` retains only `RootSourceResources`.
`SitesAssembly` now removes three of Canonical's original six scan hypotheses:
`vendor`, `numberSites`, and `templateSites`.

[observed] `SitesFrozenCalls` constructs actual S3 `CallSetup` witnesses and
original `NumberPre` / `TemplatePre` at V2's joint checkpoints.
`SitesTargetCalls` constructs the actual V2 `CallSetup` witnesses and ready
helper frames at the corresponding checkpoints. These are preparation-only
results; they do not claim the still-open heterogeneous `EntryPair` or
`ResumeData`. The target-call build passed with 5,009 jobs.

[inferred] Additional proof decision: admit frame with committed prefix zero
and the full token capacity after deriving its actual slot bound; establish
its narrow write inclusion separately from the S3 enclosing log. This uses
exactly the existing `FramePre`, rather than strengthening a caller contract.

## Exact V2 remainder and interface requests

[observed] Import `S4Shape.V2.ScanJoint.SitesAssembly`. The proved substitution is:

```lean
S4Shape.V2.ScanJoint.Sites.scan_refines_of_remaining
  (prepared : PreparedCalls)
  (numberCalls : Decimal.NumberCalls)
  (templateCalls : Quoted.Template.Calls) : ScanRefines
```

[observed] `canonical_refines_of_remaining` has these same three scan premises
plus the existing, independently owned `rootProgress` and `rootMemory` premises.
`canonical_refines_of_five_calls` expands `PreparedCalls` into the following
five precise existing propositions. No resource/source-coverage or nested
helper `CallSites` hypothesis remains in that assembly.

| Exact remaining proposition, in `S4Shape.V2.ScanJoint` | Definition / remaining content | [inferred] estimate |
|---|---|---|
| `Identifier.VendorCalls` | `Vendor.lean`: actual `PreparedPair shapeProgram fn_949 fn_949 VendorPre c d`, equal original inputs, and `ResumeData ... VendorReturned`, at the literal vendor call and its `ScanProgress.Sync`/carry/argument premises | 60–120 min |
| `Identifier.IdentCalls` | `IdentDirect.lean`: actual `PreparedPair shapeProgram fn_945 shapeIdent IdentPre c d`, equal original inputs, and `ResumeData ... IdentReturned`, at the selected identifier call and its original `Sync`/carry/argument premises | 60–120 min |
| `EmitCalls` | `Commit.lean`: actual `PreparedPair shapeProgram fn_933 shapeEmit EmitPre f v`, equal original inputs, and `ResumeData ... (AfterEmit o b r c)`, at the executed pre-emit candidate prefix | 90–180 min |
| `Decimal.NumberCalls` | `DecimalNumberCall.lean`: for every actual `CallPoint`, a paired fn_938 entry and `ResumeData ... (fun f v => ∃ result, ReturnedData cp f v result)` | 45–90 min after a common caller adapter |
| `Quoted.Template.Calls` | `TemplateCalls.lean`: for every actual template `CallPoint`, a paired fn_947 entry and `ResumeData ... (fun f v => Nonempty (ReturnedData tp f v))` | 60–120 min after a common caller adapter |

[inferred] These estimates share a caller-cell/resumption adapter and should
not be summed as independent tasks. The number/template actual source and
target preparations and ready helper frames are already proved in
`SitesFrozenCalls` and `SitesTargetCalls`; their remaining paired entries and
resumptions are not claimed closed.

[observed] The existing generic prep builders take `Callee.Sync` for an
`Invocation q caller caller P`; its `reads` relates every named caller read
(`S4Shape/Callee/Sync.lean`). V2's `ScanProgress.Sync` relates fn_934 and
`shapeScan`, synchronizing selected formals/cursor/carry values rather than
every private temporary (`S4Shape/V2/Scan/State.lean`).
`SuspendedCellMap.current` and `.values` must account for all suspended caller
cells (`S4Shape/V2/Prep/CellMap.lean`). The closed literal scan sites therefore
cannot simply be cast to these V2 relations.

[inferred] Interface request: the next caller lane should construct the
heterogeneous entry/caller transport and resumed `ScanProgress.Sync` at the
five named call relations, accounting explicitly for changed private locals.
This note does not claim those relations impossible, propose an axiom, or
change any shared type. No shared or Root file was edited.

## Verification ledger

[observed] Development builds were serial foreground `LEAN_NUM_THREADS=1 lake
build <owned module> --log-level=error`. Ordinary elaboration errors were fixed;
the following final commands validate the complete final dependency closure.
The initial cold dependency build was interrupted (exit 130) before installing
the local warm cache copies described above. Three new files had trailing
whitespace corrected after the first inventory failed; the repeated inventory
passed. No failing proof or admission remains in the final tree.

| Command (relative to its package directory unless stated) | Result |
|---|---|
| `lake build S4Shape.V2.Prep.ScanClosed --log-level=error` | Pass; 4,561 jobs; all five source rows and literal scan sites |
| `lake build S4Shape.V2.Prep.ScanTemplateClosed --log-level=error` | Pass; 4,581 jobs; all nested template sites in both programs |
| `lake build S4Shape.V2.Prep.ScanLiteClosed --log-level=error` | Pass; 4,695 jobs; unconditional V2-lite scan refinement |
| `lake build S4Shape.V2.ScanJoint.SitesTargetCalls S4Shape.V2.Prep.ScanLiteClosed --log-level=error` | Pass; 5,010 jobs after final assembly and cleanup; all actual source/target number/template setup results |
| `lake build S4Shape.V2.Prep.ScanAxioms --log-level=error` | Pass; 5,011 jobs; imports every one of the other 38 new Lean modules |
| `lake env lean -M 30000 S4Shape/V2/Prep/ScanAxioms.lean` | Pass; 210 public cones (176 theorem, 31 definition, 3 structure); zero admissions; only `propext`, `Classical.choice`, `Quot.sound` |
| Direct scan audit resource wrapper | Exit 0; 0.98 s; child peak RSS 2,005,139,456 bytes (about 1.87 GiB); measures this audit only |
| `lake build --log-level=error`, `validator-s4shape/` | Pass; 4,789 jobs; unchanged package default |
| `lake env lean -M 30000 S4Shape/V2/Axioms.lean` | Pass; 79 canonical result cones and 27 encoding blocks; zero admissions; S3 headline also reports only the three permitted axioms |
| `lake build --log-level=error`, `validator/` | Pass; 4,394 jobs; unchanged S3/default build |
| `npm run check`, repository root | Pass; 7 cap categories, 22/22 regressions, issue format, 128 LLP docs / 4,185 refs / 6,119 files; zero errors/unchecked refs; 4.68 s |
| Inline Python new-source inventory | Pass; 39 Lean modules / 5,355 lines; largest 426 lines; line cap, newline, whitespace, reference and forbidden-admission checks |
| `git diff --check`; tracked-edit inventory | Pass; no tracked file changed; all new files are in the permitted lane paths |

[observed] The repository gate inspects tracked files. Staging is forbidden;
these 39 Lean modules and this note remain untracked. The orchestrator must
rerun `npm run check` after adding them. The Lean audit above independently
checks their actual imported proof/definition cones.

## Capacity-error resumption, 2026-10-26

[observed] Restart (`date -u`): **2026-10-26 14:10:20 UTC**. The inherited
39 Lean modules and this note survived untracked; the initial serial
`lake build S4Shape.V2.Prep.ScanAxioms --log-level=error` passed (5,011 jobs).
The deadline restarts at 16:40:20 UTC, with the one-hour checkpoint at
15:10:20 and proof cutoff at 16:25:20. No commit or staging is performed.

[observed] The recovered five source rows, literal scan sites, unconditional
V2-lite scan refinement, V2 vendor refinement and number/template nested
sites are still proved. The exact five original heterogeneous call relations
listed above remain explicit in `SitesAssembly`.

[inferred] Further proof construction: invoke scalar helpers with the actual
prepared state and frame but an empty suspended stack, then transport their
successful executions back to their real stacks. This avoids requiring equal
values for discarded caller temporaries. It does not change `EntryPair`, the
source/target programs, or claim the original `PreparedPair` exists.

[observed] `SitesDetached` and `SitesDetachedCalls` build. Number/template
source and target setup theorems now also expose the exact formal inputs and
target buffer descriptors. `number_detached_call` and
`template_detached_call` construct complete detached invocations at the actual
joint checkpoints, with original preconditions, public memory, contracts and
pools. `SitesStackSyntax` and `SitesStackSteps` build: helper call-graph
closure, exact stack transport of every next step, finite segment and safety.
Work continues on restored helper runs and actual resumption.

[observed] **14:49:07 UTC** (`date -u`): `SitesClosedHelpers` builds and
supplies `scan_refines_of_prepared : PreparedCalls → ScanRefines` and
`canonical_refines_of_prepared` with only the same PreparedCalls and the two
independent root rows. The actual number and template invocations, returns,
ordered template writes, caller invariants and exact continuations are closed.
`SitesEndpointAdmissions` also builds: vendor and ident resumption follows
from `VendorAdmissions` and `IdentAdmissions`, which require only each actual
PreparedPair and the two unchanged input identities, without ResumeData.
Its canonical assembly keeps these two admissions plus EmitCalls and the root
rows explicit. Work continues reducing those admissions to scalar maps.

## Second capacity-error resumption, 2026-10-26

[observed] Restart (`date -u`): **2026-10-26 15:09:56 UTC**. The inherited
62 Lean modules and notes remain untracked. One-hour checkpoint: 16:09:56;
proof cutoff: 17:24:56; deadline: 17:39:56 UTC. The recovered source audit
passes (5,011 jobs), and endpoint-map plus direct emit execution modules
build (5,058 jobs). No staging, commit, remote command or subagent is used.

[inferred] Continue with actual helper executions and exact caller-stack
transport, then assemble the same joint route relation without requiring
an injection of every discarded frozen caller temporary. Existing public
types and original canonical hypotheses remain unchanged.

## Second-resumption closure and handoff

[observed] **2026-10-26 15:33:58 UTC** (`date -u`, after the successful
`SitesClosed` build): all owned scan goals are closed. `SitesEmitExecution`
passed with 5,078 jobs and `SitesClosed` with 5,079. This is before the restarted
one-hour checkpoint (16:09:56), proof cutoff (17:24:56), and deadline
(17:39:56). There is no early fallback or unproved owned row substituted for
completion. The prior "Exact V2 remainder" is superseded by this assembly.

[observed] The recovered worktree contained **62** Lean modules, not the
historical resumption note's 64. This resumption adds 21, for **83 Lean modules**
and this note. `ScanAxioms` now imports the other 82 modules and checks every
theorem and definition cone in them, including the recovered modules absent
from its old 210-name list. `SitesEmitRun` additionally returns the actual
ordered store trace. No tracked source, Root module, shared interface,
frozen program, compiler or S3 file was edited.

[observed] Targets 1 and 2 are complete:

- `ScanCoverage.scan_source_resources` supplies vendor, ident, number,
  template and emit from the single covered frozen S3 scan run.
- `ScanCoverage.scan_call_sites interface lookups` directly replaces the
  conclusion of `SourceAssembly.scan_call_sites_of_emit_origins`. It needs
  neither residual scalar/template source rows nor `ScanEmitOrigins`.
- `ScanCoverage.literal_scan_call_sites` and
  `literal_scan_prepared_rows` are unconditional. Pass
  `scan_source_resources` as the scan argument of
  `lite_call_sites_of_resources` / `lite_prepared_rows_of_resources`.
- `ScanCoverage.literal_scan_refines` is unconditional for V2-lite.
  `literal_root_refines_of_resources` still takes the root lane's
  `RootSourceResources`; this lane does not claim that independent root row.

[observed] Target 3 is complete at the unchanged canonical scan boundary.
Import `S4Shape.V2.ScanJoint.SitesClosed` and use:

```lean
S4Shape.V2.ScanJoint.Sites.scan_refines : S4Shape.V2.ScanRefines
```

[observed] `Sites.scan_progress`, `scan_values`, `scan_memory`, and
`scan_stores` are also unconditional. All five actual helper invocation paths
(vendor, ident, number, template and emit) are proved; source and target access
safety, original inputs, initialized/public bytes, scalar effects, exact
continuations and ordered stores are retained. The exact canonical remainder is:

```lean
S4Shape.V2.ScanJoint.Sites.canonical_refines_of_root_rows
  (rootProgress : EmitRefines → ScanRefines → RootCompletes)
  (rootMemory : EmitRefines → ScanRefines → RootMemoryAgrees)
  : Refines lexerS3 shapeImage.toArtifact
```

[observed] This replaces the scan use of `Canonical.lean`'s six-hypothesis
assembly; that shared module is unchanged. No scan hypothesis remains in the
new assembly. The old `PreparedCalls`, `Decimal.NumberCalls`, and
`Quoted.Template.Calls` propositions, which package total suspended-caller
`PreparedPair` maps, are **not** claimed as proved values. Their execution
consequences are proved directly and feed the same joint route relation. No
weaker public contract or new trusted premise is introduced.

[inferred] Additional proof decisions in this resumption:

1. Detach only the source stack for vendor/ident refinement, keep the actual
   target stack and prove its real freshness/caller bounds. Transport the
   frozen run through its closed helper call graph. This avoids the old
   syntactic return test's failure on V2 ident's final `ret; skip` without
   modifying that checker, either function, `EntryPair`, or `CellMap`.
2. Replace prepared-call assumptions in the finite route assembly with actual
   execution relations. Because the original lane modules are not owned here,
   the finite assembly proofs are reused in new `SitesExecute*` modules;
   all lexical predicates, checkpoint types and lower arithmetic proofs stay
   the existing ones.
3. Identify arbitrary supplied pre-emit paths with the existing scalar
   preparations by `paths_same_continuation`. This supplies their exact
   no-write effects rather than assuming a stronger prefix relation.
4. Execute S3 emit through its existing checked summary and V2 emit through
   its closed body proof. Retain each actual store trace and compare the
   same token payload list; restore the frozen scan invariant from S3's
   `scan_invariant_after_token` and build the original joint `Sync`.

[observed] Interface requests: **none for scan**. The orchestrator can import
`SitesClosed` and replace the three `SemanticRows` scan fields with
`fun _ _ => Sites.scan_progress`, `fun _ _ => Sites.scan_values`, and
`fun _ _ => Sites.scan_memory`, or use `canonical_refines_of_root_rows`
directly. The two root rows and V2-lite's root resource rows remain independently
owned; no parameter-free whole-program theorem is claimed here.

## Second-resumption verification

[observed] All Lean commands are foreground, serial, with `LEAN_NUM_THREADS=1`
and the package's 30,000 MB heap limit (direct audits use `-M 30000`). The
resumed `ps` attempt was denied by the sandbox. The direct complete lane audit's
resource wrapper measured only that audit: **11.047 seconds**, peak child RSS
**2,032,828,416 bytes** (about 1.89 GiB), exit 0. No build-wide RSS measurement
is claimed.

| Final verification command | Result |
|---|---|
| `lake build S4Shape.V2.Prep.ScanAxioms --log-level=error` | Pass; 5,081 jobs; imports all other 82 owned Lean modules |
| `lake env lean -M 30000 S4Shape/V2/Prep/ScanAxioms.lean` (foreground Python resource wrapper) | Pass; 867 theorem cones and 167 definition cones; zero admissions; standard three axioms only; closed scan and root-only canonical types pinned |
| `lake build S4Shape.V2.ScanJoint.SitesClosed --log-level=error` | Pass; 5,079 jobs; unconditional complete V2 scan refinement, all three projections and ordered stores |
| `lake build --log-level=error`, validator-s4shape | Pass; 4,789 jobs; unchanged default target |
| `lake env lean -M 30000 S4Shape/V2/Axioms.lean` | Pass; 79 canonical result cones and 27 encoding blocks; zero admissions; S3 headline also has only standard axioms |
| `lake build --log-level=error`, validator | Pass; 4,394 jobs; S3 default build unchanged |
| `lake env lean -M 30000 Validator/S3/Axioms.lean`, validator | Pass; zero admissions, 26,632 reachable declarations, 127 owned declarations, 1,501 kernel-audited Lean sources, no project overrides |
| `npm run check`, repository root | Pass; 7 caps categories, 22/22 regressions, issue format, 128 LLP docs / 4,229 refs / 6,163 files; zero errors/unchecked refs; 5.03 s |
| Inline Python complete new-source inventory | Pass; 83 Lean modules / 9,628 lines, largest 426; lane fence, source cap, newline, whitespace, LLP references and forbidden admissions/overrides |
| `git diff --check`; `git diff --exit-code -- validator showcase/lexer/fragment/ir validator-s4shape/S4Shape/V2/Prep/Root`; tracked-edit inventory | Pass; zero tracked modifications; HEAD b079954b, branch sc-s4cscan; no staging or commit |

[observed] Recovered build checks also passed: the old source audit (5,011 jobs)
and `SitesEndpointMaps` plus `SitesEmitRun` (5,058). Intermediate proof builds
had ordinary elaboration errors which were repaired. One frozen-emitter proof
hit its deterministic heartbeat budget after an unqualified name resolved to
the target emitter; fully qualifying the frozen helpers fixed it. No large
normalization proof or admission was introduced. Recorded foreground sessions
were interrupted while diagnosing that mismatch. An initial build command used
the repository root and failed for lack of a lakefile; subsequent commands use
the package directory. No such failure remains in the final module closure.

[observed] The repository gate sees only tracked files. All 83 Lean modules
and this note remain untracked because staging is explicitly forbidden. The
orchestrator must add them and rerun `npm run check`; the complete lane audit
above independently checked their actual proof/definition cones.

## Complete current lane file manifest

[observed] All current untracked lane files (paths relative to
`validator-s4shape/`):

- `S4Shape/V2/Prep/CSCAN-NOTES.md`
- `S4Shape/V2/Prep/ScanAdmissions.lean`
- `S4Shape/V2/Prep/ScanAxioms.lean`
- `S4Shape/V2/Prep/ScanCheckedCoverage.lean`
- `S4Shape/V2/Prep/ScanClosed.lean`
- `S4Shape/V2/Prep/ScanCommentCoverage.lean`
- `S4Shape/V2/Prep/ScanCommitCoverage.lean`
- `S4Shape/V2/Prep/ScanContinuation.lean`
- `S4Shape/V2/Prep/ScanCoverage.lean`
- `S4Shape/V2/Prep/ScanDecimalCoverage.lean`
- `S4Shape/V2/Prep/ScanDecimalRoute.lean`
- `S4Shape/V2/Prep/ScanFragmentCoverage.lean`
- `S4Shape/V2/Prep/ScanFrameBounds.lean`
- `S4Shape/V2/Prep/ScanFrameEntry.lean`
- `S4Shape/V2/Prep/ScanFrameModel.lean`
- `S4Shape/V2/Prep/ScanFramePrefix.lean`
- `S4Shape/V2/Prep/ScanFrameSource.lean`
- `S4Shape/V2/Prep/ScanIdentCalls.lean`
- `S4Shape/V2/Prep/ScanIdentEndpoints.lean`
- `S4Shape/V2/Prep/ScanIdentFront.lean`
- `S4Shape/V2/Prep/ScanIdentPrimitives.lean`
- `S4Shape/V2/Prep/ScanIdentPunctuation.lean`
- `S4Shape/V2/Prep/ScanIdentRoute.lean`
- `S4Shape/V2/Prep/ScanLiteClosed.lean`
- `S4Shape/V2/Prep/ScanLoopCoverage.lean`
- `S4Shape/V2/Prep/ScanQuotedPrimitives.lean`
- `S4Shape/V2/Prep/ScanQuotedRoute.lean`
- `S4Shape/V2/Prep/ScanQuotedSimple.lean`
- `S4Shape/V2/Prep/ScanRunCoverage.lean`
- `S4Shape/V2/Prep/ScanSourceAssembly.lean`
- `S4Shape/V2/Prep/ScanSourceRows.lean`
- `S4Shape/V2/Prep/ScanTemplateClosed.lean`
- `S4Shape/V2/Prep/ScanTemplateCoverage.lean`
- `S4Shape/V2/Prep/ScanThresholdEntry.lean`
- `S4Shape/V2/ScanJoint/SitesAssembly.lean`
- `S4Shape/V2/ScanJoint/SitesCallerEntry.lean`
- `S4Shape/V2/ScanJoint/SitesClosed.lean`
- `S4Shape/V2/ScanJoint/SitesClosedHelpers.lean`
- `S4Shape/V2/ScanJoint/SitesDetached.lean`
- `S4Shape/V2/ScanJoint/SitesDetachedCalls.lean`
- `S4Shape/V2/ScanJoint/SitesEmitBundle.lean`
- `S4Shape/V2/ScanJoint/SitesEmitEffect.lean`
- `S4Shape/V2/ScanJoint/SitesEmitExecution.lean`
- `S4Shape/V2/ScanJoint/SitesEmitFrozen.lean`
- `S4Shape/V2/ScanJoint/SitesEmitFrozenEffect.lean`
- `S4Shape/V2/ScanJoint/SitesEmitInputs.lean`
- `S4Shape/V2/ScanJoint/SitesEmitPrefix.lean`
- `S4Shape/V2/ScanJoint/SitesEmitPrepare.lean`
- `S4Shape/V2/ScanJoint/SitesEmitResources.lean`
- `S4Shape/V2/ScanJoint/SitesEmitRun.lean`
- `S4Shape/V2/ScanJoint/SitesEmitState.lean`
- `S4Shape/V2/ScanJoint/SitesEmitTrace.lean`
- `S4Shape/V2/ScanJoint/SitesEndpointAdmissions.lean`
- `S4Shape/V2/ScanJoint/SitesEndpointDetached.lean`
- `S4Shape/V2/ScanJoint/SitesEndpointEntries.lean`
- `S4Shape/V2/ScanJoint/SitesEndpointExecution.lean`
- `S4Shape/V2/ScanJoint/SitesEndpointInvocations.lean`
- `S4Shape/V2/ScanJoint/SitesEndpointMaps.lean`
- `S4Shape/V2/ScanJoint/SitesEndpointRestore.lean`
- `S4Shape/V2/ScanJoint/SitesEndpointResume.lean`
- `S4Shape/V2/ScanJoint/SitesEndpointSource.lean`
- `S4Shape/V2/ScanJoint/SitesExecuteCommit.lean`
- `S4Shape/V2/ScanJoint/SitesExecuteDecimal.lean`
- `S4Shape/V2/ScanJoint/SitesExecuteIdent.lean`
- `S4Shape/V2/ScanJoint/SitesExecuteIdentifier.lean`
- `S4Shape/V2/ScanJoint/SitesExecutePunct.lean`
- `S4Shape/V2/ScanJoint/SitesExecuteQuoted.lean`
- `S4Shape/V2/ScanJoint/SitesExecuteRows.lean`
- `S4Shape/V2/ScanJoint/SitesExecuteVendor.lean`
- `S4Shape/V2/ScanJoint/SitesFrozenCalls.lean`
- `S4Shape/V2/ScanJoint/SitesMapBounds.lean`
- `S4Shape/V2/ScanJoint/SitesNumber.lean`
- `S4Shape/V2/ScanJoint/SitesNumberInvocation.lean`
- `S4Shape/V2/ScanJoint/SitesRestored.lean`
- `S4Shape/V2/ScanJoint/SitesRestoredTrace.lean`
- `S4Shape/V2/ScanJoint/SitesScalarReturn.lean`
- `S4Shape/V2/ScanJoint/SitesStackSteps.lean`
- `S4Shape/V2/ScanJoint/SitesStackSyntax.lean`
- `S4Shape/V2/ScanJoint/SitesTargetCalls.lean`
- `S4Shape/V2/ScanJoint/SitesTemplate.lean`
- `S4Shape/V2/ScanJoint/SitesTemplateCoordinates.lean`
- `S4Shape/V2/ScanJoint/SitesTemplateInvocation.lean`
- `S4Shape/V2/ScanJoint/SitesTemplateRun.lean`
- `S4Shape/V2/ScanJoint/SitesVendor.lean`


[observed] Final end (`date -u`): **2026-10-26 15:41:16 UTC**. All owned targets
completed before the restarted one-hour checkpoint; its open-goal/revised-estimate
checkpoint and 2h15m cutoff were not reached. The latest complete lane audit and
S3 audit both passed. No stage, stash, checkout, reset, commit or push was used.
