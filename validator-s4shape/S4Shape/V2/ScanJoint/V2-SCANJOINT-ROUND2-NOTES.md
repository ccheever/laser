# ScanJoint round 2: last three execution rows

[inferred] Codex lane `sc-s4vscan`, following the orchestrator's round-2 brief
and LLP 0002.003 §11.8. Scope is `ScanJoint/` only. The brief is not a
confirmed statement by ccheever. No shared relation, frozen program, compiler,
S3 file, root module, index, commit, remote service or held-out input changed.

[observed] Start (`date -u`): **2026-10-26 10:34:49 UTC**, HEAD
`ae4d951b0020`. One-hour checkpoint would be 11:34:49, proof cutoff 12:49:49,
and deadline 13:04:49 UTC. The requested owned proofs finished at
**10:49:53 UTC**, before the one-hour checkpoint; there is no early fallback
or revised estimate replacing unfinished owned proof work.

## Closed results

[observed] `Decimal.number_refines` and
`Decimal.number_invocation_of_callSites` reuse
`Callee.Round3.number_ordinary_rows` and the closed threshold refinement from
`Callee.LiteWireLeaves`. The number body is unchanged in V2. There is no
number-refinement hypothesis in the public scan assembly. Its residuals are
`Decimal.NumberCalls` and the nested threshold `Decimal.NumberCallSites`.
The targeted build passed at **10:36:18 UTC**, 4,149 jobs.

[observed] `StringLiteral.refusal_return_sites` is closed. The frozen and V2
finite read-execution wrappers retain the actual pending literal return while
reusing the existing interpreter for every normal prefix. `RefusalPoint`
now carries those proved literal tasks; its constructor proves both fields
from the existing end-of-input and invalid-escape executions. This strengthens
the witness rather than weakening the return-site predicate or the scan's
return-site interface. `StringFailure` passed at **10:41:43 UTC**, 2,901 jobs.

[observed] `Template.template_traced` and `Template.template_refines` reuse
round 3's unchanged template ordinary body and source/region certificates.
`OrdinaryTrace` augments the existing replay with the actual ordered typed
store list. Normal/control/load/assignment steps have empty store traces;
store steps retain matching addresses, types and values. `FrameTrace` reuses
the closed frame source certificates to replay its four real stores; `at`
uses the closed read-only refinement. Calls append the real callee trace
through actual preparation and return transitions. `TemplateRefinement`
passed at **10:46:59 UTC**, 4,153 jobs.

[observed] `Template.invocation_of_callSites` supplies the same traced runs
to the prepared caller's `ResumeData`, then builds the actual safe paired call
path. `Template.Calls` no longer contains its former universal store-trace
hypothesis. It contains only a `PreparedPair`, the two input identities, and
resumption data. The final lane build passed at **10:49:53 UTC**, 4,873 jobs.

## Exact scan handoff to sc-s4cprep

[observed] `scan_refines_of_calls` in `Canonical.lean` has exactly these
arguments, in this order (names are relative to `S4Shape.V2.ScanJoint`):

```lean
(vendor : S4Shape.Callee.VendorRefines shapeProgram)
(prepared : PreparedCalls)
(numberSites : Decimal.NumberCallSites)
(numberCalls : Decimal.NumberCalls)
(templateSites : Quoted.Template.CallSites)
(templateCalls : Quoted.Template.Calls)
```

[observed] `PreparedCalls` has exactly three fields:
`vendor : Identifier.VendorCalls`, `ident : Identifier.IdentCalls`, and
`emit : EmitCalls`. They are unchanged prepared admission/resumption rows.
`Decimal.NumberCalls` is the existing prepared `fn_938` call and
`ResumeData ... (fun _ _ _ => False) []` producing its `ReturnedData`.
`Template.Calls` is the prepared `fn_947` call and
`ResumeData ... Callee.templateWrites []` producing
`Nonempty (Template.ReturnedData tp f v)`. Neither call row assumes an
actual target execution, target safety, or a common store trace.

[observed] The two nested helper rows expand exactly to:

```lean
Callee.CallSites shapeProgram Callee.numberRow
  (Callee.Sync (fun _ _ _ => False) [])
  Unit Callee.LiteWire.numberCallees (fun _ => True)

Callee.CallSites shapeProgram Callee.templateRow
  (Callee.Sync Callee.templateWrites [])
  Bool Callee.LiteWire.templateCallees (fun _ => True)
```

[observed] `numberCallees ()` is `thresholdRow`; `templateCallees false` is
`atRow`; `templateCallees true` is `frameRow`. These are the existing
`LiteWire` families specialized to `V2.shapeProgram`, not `Lite.program`.
No `EntryPair` or `CellMap` is constructed by this lane. All entries come
from supplied invocations or prepared calls. The public scan assembly has no
string-return, number-refinement, template-refinement, template-trace,
number-invocation, or template-invocation hypothesis.

## Canonical integration and interface requests

[observed] `semantic_rows_of_joint` fills the three existing `SemanticRows`
scan fields from `literal_rows_of_callee_calls` using one joint replay.
`canonical_refines_of_joint` (also exposed as `canonical_refines_of_calls`)
concludes exactly `Refines lexerS3 shapeImage.toArtifact`, with the six scan
arguments above and these two independent root arguments:

```lean
(rootProgress : EmitRefines → ScanRefines → RootCompletes)
(rootMemory : EmitRefines → ScanRefines → RootMemoryAgrees)
```

[observed] `RootJoint/` is absent from this snapshot. These two arguments
therefore remain explicit for lane `sc-s4vroot`; the full canonical corollary
cannot yet have only call-preparation hypotheses. The scan theorem itself
has exactly the requested prepared-call/CallSites rows and vendor refinement.
No root proof or root file was changed.

[inferred] Orchestrator assembly: instantiate the six scan arguments with
sc-s4cprep's rows, and the two root arguments with sc-s4vroot's output.
Alternatively use `scan_refines_of_calls` directly as that lane's `ScanRefines`.
There are no additional owned lexical execution rows. Prepared rows and
nested CallSites remain open for their assigned lane; no new estimate is
claimed for that concurrent work.

## Decisions beyond the brief

[inferred] Strengthen `RefusalPoint` with proved pending-literal fields so
those exact execution witnesses retain syntax information. Keep separate
small wrappers for the frozen CoreRules and V2 Hoare interpreters because
they have distinct `Flow` and `Checked` types. Put the trace augmentation in
owned modules rather than changing the shared `Callee.Sync` or `BodyRows`.
Use existential traced runs selected by the same replay as refinement,
rather than assume trace agreement of arbitrary completed runs. Remove the
unneeded `EmitRefines →` wrapper from the template prepared-call row. Expose
an exact scan-only theorem and keep the independent root arguments honest
in the canonical corollary.

## Files

[observed] Created Lean modules: `NumberRefinement`, `StringLiteralExec`,
`StringFrozenLiteralExec`, `OrdinaryTrace`, `HelperTraceRuns`, `FrameTrace`,
`TemplateRefinement`. Changed Lean modules: `DecimalNumberCall`,
`StringReturnSyntax`, `StringFailure`, `TemplateInvocation`, `TemplateCalls`,
`Literal`, `CalleeRows`, `Canonical`, `Axioms`. This note and the appended
round-2 pointer in `SCANJOINT-NOTES.md` are the only prose changes.

## Verification

[observed] All Lean builds use `LEAN_NUM_THREADS=1` and the foreground
`/tmp/sc-s4vscan-monitored.py` wrapper. The package retains its 30,000 MB
heap cap. No process was stopped for memory. One final package audit
accidentally overlapped the still-running default build for about 1.5 seconds
(10:50:59–10:51:00); both completed checks are recorded separately below.
All other Lean invocations were serial. No detached execution or subagent
was used.

[observed] Development builds of `NumberRefinement`, `StringLiteralExec`,
`StringFailure`, `OrdinaryTrace`, `HelperTraceRuns`, `TemplateRefinement`,
and `Axioms` all reached passing results. Intermediate elaboration failures
involved the two interpreter namespaces, explicit inferred store arguments,
and dependent path elimination; all are covered by the final lane audit.
One mistargeted Lake command ran from the repository root, found no Lake
configuration, and exited 1; it changed no source or cache. These failures
are not counted as passing verification.

[observed] Direct lane audit at **10:50:24–10:50:26 UTC**:
`lake env lean -M 30000 S4Shape/V2/ScanJoint/Axioms.lean` passes **2,619 theorem
cones**, zero admissions, exact old and new interface types, and 22 printed
headline axiom sets containing only `propext`, `Classical.choice`, `Quot.sound`.
The initial independent scope/import/line/whitespace/admission-token inspection
passes: **132 Lean sources**, every module imported by the lane audit, largest
430 lines, all writes confined to `ScanJoint/`.

[observed] `npm run check` passes at 10:50 UTC in 6.92 seconds: 7 budget
categories, **22/22** caps regressions, issue formatting, **128 LLP docs / 4,046
refs / 5,978 files**, zero errors or unchecked refs. It sees tracked files;
no staging is authorized, so the orchestrator must rerun after adding new files.

[observed] Direct package audit at **10:50:59–10:51:00 UTC**:
`lake env lean -M 30000 S4Shape/V2/Axioms.lean` passes **79 result cones and
27 encoding blocks**, zero admissions and standard-only headline axiom sets.

[observed] Final verification ledger (job totals include cached/replayed dependencies):

| Directory | Command | Result |
| --- | --- | --- |
| `validator-s4shape/` | `lake build S4Shape.V2.ScanJoint.NumberRefinement --log-level=error` | PASS, 4,149 jobs |
| `validator-s4shape/` | `lake build S4Shape.V2.ScanJoint.StringLiteralExec --log-level=error` | PASS, 2,900 jobs |
| `validator-s4shape/` | `lake build S4Shape.V2.ScanJoint.StringFailure --log-level=error` | PASS, 2,901 jobs |
| `validator-s4shape/` | `lake build S4Shape.V2.ScanJoint.OrdinaryTrace --log-level=error` | PASS, 4,150 jobs |
| `validator-s4shape/` | `lake build S4Shape.V2.ScanJoint.HelperTraceRuns --log-level=error` | PASS, 4,151 jobs |
| `validator-s4shape/` | `lake build S4Shape.V2.ScanJoint.TemplateRefinement --log-level=error` | PASS, 4,153 jobs |
| `validator-s4shape/` | `lake build S4Shape.V2.ScanJoint.Axioms --log-level=error` | PASS, 4,873 jobs; final completed 10:49:53 UTC |
| `validator-s4shape/` | `lake env lean -M 30000 S4Shape/V2/ScanJoint/Axioms.lean` | PASS, 2,619 theorem cones, 22 standard-only headlines, zero admissions |
| `validator-s4shape/` | `lake build --log-level=error` | PASS, 4,789 jobs; 10:50:30–10:52:29 UTC |
| `validator-s4shape/` | `lake env lean -M 30000 S4Shape/V2/Axioms.lean` | PASS, 79 result cones + 27 encoding blocks; zero admissions |
| `validator/` | `lake build --log-level=error` | PASS, 4,394 jobs; 10:53:10–10:53:11 UTC |
| Repository root | `npm run check` | PASS, 7 categories; 22/22 regressions; issues; 128 LLP docs / 4,046 refs / 5,978 files |
| Repository root | `git diff --check` | PASS |
| Repository root | `git diff --exit-code -- validator showcase/lexer/fragment/ir validator-s4homes validator-s4v2r showcase/lexer/arm-d/image` | PASS; S3, frozen IR, recipe integration and deployed artifacts unchanged |
| Repository root | Independent Python import/scope/caps/whitespace/admission-token inspection | PASS; 132 Lean modules; 18 deliverables; every module imported by lane audit; largest 430 lines |

[observed] `lake env lean -M 30000 Validator/S3/Axioms.lean` in `validator/`
passes at **10:53:45–10:54:27 UTC**: **26,632 reachable declarations**, 127
owned declarations, **1,501 kernel sources**, zero admissions, no project
overrides, all literal/headline rejection regressions pass. Its existing
semireducible hostile-numeral probe warning is unchanged.

[observed] Final `npm run check` after writing this report passes in **5.84 s**:
7 budget categories, **22/22** regressions, issue formatting, **128 LLP docs /
4,046 refs / 5,979 files**, zero errors or unchecked refs. `git diff --check`
and the frozen/S3/recipe/image unchanged check also pass. Final scope inventory
is **10 modified paths and 8 new paths**, all under `ScanJoint/`; seven new
Lean modules and one new note. Every one of the 132 Lean modules is imported
by the lane audit. The largest is 430 lines.

[observed] Maximum monitored owned-process RSS this round was
**2,415,968,256 bytes**, during the direct S3 audit. No 38-GB monitor stop or
40-GB process occurred. No staging, commit, stash, checkout, reset, push,
remote operation, detached process, held-out input, or subagent was used.


[observed] End checkpoint (`date -u`): **2026-10-26 10:55:07 UTC**.
Elapsed: **20 minutes 18 seconds**. No one-hour checkpoint or 2h15m cutoff
was reached; proving finished before either, with only the assigned external
prepared-call and root interfaces remaining. No commit made.
