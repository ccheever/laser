# ScanJoint consolidated scan replay

[inferred] Codex lane `sc-s4vscan`, following the orchestrator's brief and
LLP 0002.003.001 §3 decision 11 on `main`. This is an orchestrator decision,
not a confirmed statement by ccheever. Foundation is empty. Scope: new files
in `S4Shape/V2/ScanJoint/` only; no shared relation or assembly is edited.

[observed] Start (`date -u`): **2026-10-26 06:14:33 UTC**, HEAD `8e99e8bf`.
One-hour checkpoint: 07:14:33; proof cutoff: 08:29:33; deadline: 08:44:33 UTC.

## Governing context

[observed] Read `CLAUDE.md`, `rules/RULES.md`, `rules/NOT-DOING.md`, root LLP,
foundation/current, LLP 0002.003 §§11.5/11.7/11.8, SEARCH/LOWERING,
SPLIT/FACTS/S4SHAPE-REPORT, all three scan notes, and decision 11 plus the
Astra/Fable/Grok method-panel records from `main`. The worktree does not have
LLP 0002.003.001; `git show main:<path>` supplies it read-only.

## Closed relation and projections

[observed] `PairedPath` retains both actual safe, immutable, scope-local paths
and one ordered typed store list with an actual `ScanMemory.Trace` on each
side. `Finished` strengthens `ScanValues.Replay.Finished` with the memory
route's public initialized bytes, byte effect and protected reads, plus
`ScanMemory.CellEffect`. Back edges retain the existing full `Header.Sync`.

[observed] `Route.values`, `.progress`, `.memory` project those same witnesses
to all three original route interfaces. `whitespace` and `comment` are closed
with no callee premise. They reuse the checked scalar prefixes and retain
empty ordered store traces through their actual continue/break transitions.

[observed] A single cursor-rank induction in `Loop.lean` builds `ExactReplay`.
Initialization and admission retain their actual empty traces. `Assembly.lean`
derives `scanProgress`, `scanValues`, `scanMemory`, `scanStoreTraces` and
`scanRefines` from it. Generic returned-endpoint uniqueness identifies these
witnesses with every arbitrary supplied `PairedRuns`; `FrozenReturnMatches`
supplies S3's effect at that endpoint. Scalar assembly consumes the memory
projection, so there is no circular memory premise.

[observed] At **06:24:47 UTC**, `lake build S4Shape.V2.ScanJoint.Assembly
--log-level=error` had passed (2,797 jobs). Its printed headlines use only
`propext`, `Classical.choice`, `Quot.sound`. Identifier, decimal, quoted remain
explicit `ScanJoint.Rows` fields. Identifier proof work continues.

## Development and resource record

[observed] The new worktree's cache was cold. The initial targeted build was
interrupted (exit 130) after 104 jobs. Copy-on-write copies of the warm
`sc-s4sp` validator and shape build caches were placed in this worktree;
source trees and sibling caches were untouched. All subsequent work uses
one foreground Lean/Lake workload, `LEAN_NUM_THREADS=1`, package heap cap
30,000 MB. `ps -o pid,rss,command -p $$` is sandbox-denied.

[observed] Corrected development failures: ambiguous `Origin`, one missing
explicit trace footprint, a generated proof line missing its constructor,
and one build launched from the repository root instead of the package.
Failed elaborations are not counted as proofs or passing verification.

[inferred] Implementation choices beyond the brief: retain a shared typed
store list on every route chunk, keep cell effects explicitly on early exits,
and perform one joint loop induction before projecting the canonical fields.
No generic optimizer checker, process gate, tracker or admission is added.

## One-hour checkpoint

[observed] `date -u`: **2026-10-26 07:15:08 UTC** (60 minutes 35 seconds).
Closed in the joint relation: whitespace/comment; complete initial/admission/
load prefixes with ordered traces; one loop induction and all three canonical
fields plus store matching, conditional on the token routes; diagnostic column;
non-slash entry through the actual vendor setup; the whole vendor setup,
including its dash call, conditional on `VendorCalls` and the single named
`Callee.VendorRefines shapeProgram`; identifier/punctuation selector equality;
and actual paired execution to the selected identifier/punctuation arm.
`lake build S4Shape.V2.ScanJoint.IdentifierRouting --log-level=error` passed
2,848 jobs at the 07:13:08 UTC reading. `Vendor` passed 2,846 jobs; its headline
uses only the standard three axioms. Sampled Lean peaks in these builds stayed
below 1.9 GB. No memory threshold was triggered.

[observed] Open: the complete identifier route (positive identifier arm,
punctuation arm, the slash/noncomment entry case, and the common emit join).
Decimal and quoted have not been attempted. `VendorCalls` is a local prepared
call/resumption relation, not a closed callee preparation proof: it receives
the actual callee segments and ExitPair, and supplies checked returns and
resumed scalar/caller alignment. It assumes no target execution or store trace.
No `EntryPair` is constructed in this lane and no root-equality projection is
used by its proofs.

[inferred] Revised remaining estimate for the full identifier route:
**60–120 lane-minutes**, with uncertainty in punctuation and emit resumption.
The original 35–90-minute estimate did not cover all the shared strengthening
and integration work. Continue proving until the 08:29:33 UTC cutoff; this
estimate does not trigger an early fallback or proof stop.

## Resumption — capacity interruption

[observed] Resumed `date -u`: **2026-10-26 08:02:51 UTC**. The user reports
that model-service capacity interrupted the previous session and restarts the
2.5-hour deadline: checkpoint 09:02:51, proof cutoff 10:17:51, deadline 10:32:51.
The old timestamps above are historical. All inherited untracked modules were
read, and their identifier/punctuation/slash/assembly roots built successfully.
The main worktree's untracked `llp/0002.003.001-s4-search-record.research.md`
and method-panel records were read directly; they are absent from committed
`main`, so `git show main:<path>` is not a working access path in this session.

[observed] At **08:04 UTC**, `IdentifierClosed` built (2,880 jobs). It assembles
the inherited direct/vendor identifier arms, slash entry and complete punctuation
path (including checked `punct` invocation and refusal) into one `identifier :
VendorRefines shapeProgram → PreparedCalls → EmitRefines → IdentRefines →
Route ScanProgress.Identifier`. `PreparedCalls` contains only prepared
vendor/ident/emit admissions and resumed-caller relations; it is intentionally
explicit and remains the callee-lane integration obligation authorized by the
brief. It is not a parameter-free identifier theorem. Decimal and quoted remain
lexical route hypotheses. The joint route projects to all three families.

[inferred] Continue with decimal; reuse the common front/vendor dispatch,
proved numeric interior and common commit. The representative identifier route
has no remaining lexical or punctuation execution sub-row.

## Resumed one-hour checkpoint

[observed] Checkpoint `date -u`: **2026-10-26 09:04:17 UTC** (61 minutes 26 seconds after the
resumption clock began at 08:02:51). The consolidated
literal assembly builds: `lake build S4Shape.V2.ScanJoint.Literal
--log-level=error`, **2,924 jobs**, completed **08:59:25 UTC**. Direct replay of
`ScanJoint/Axioms.lean` at **09:00:55–09:00:56 UTC** checks **657 theorem cones**
(including generated internal theorems), zero admissions, the exact identifier
route type and all three canonical scan-field types. All nine printed theorem
axiom sets are exactly `propext`, `Classical.choice`, `Quot.sound`.

[observed] Closed: whitespace/comment; identifier including vendor/direct
ident, slash, punctuation and emit joins under the permitted prepared calls and
named vendor refinement; all decimal routing/numeric loops, no-exponent tail,
accepted-exponent ingress, refusal/success joins and emit, reduced to the actual
number invocation; all three quoted selectors; a single paired color-loop
induction, actual initialization and count guards through `Color.PostPoint`;
and color refusal/common-emit assembly over its finite post-code residual.

[observed] Remaining exact fields in `LiteralRows`: `calls : PreparedCalls`
(the authorized emit/ident/vendor admission/resumption relations),
`number : Decimal.NumberInvocation`, and `quoted : Quoted.Subrows`.
The latter has `stringLiteral : EmitRefines → Quoted.ArmReplay .stringLiteral`,
`template : EmitRefines → Quoted.ArmReplay .template`, and
`colorPost : Quoted.Color.PostReplay`. The named vendor refinement remains a
separate theorem argument. `Decimal.number_invocation` reduces its field to
`Callee.numberRow.Refines shapeProgram` plus `Decimal.NumberCalls`; these are
additional unresolved callee obligations, not assumed closed by the brief.
The representative identifier has no lexical execution residual.

[inferred] Revised remaining estimates: finite color post/actual direct-at
calls **25–55 min**; string arm **40–90 min**; template arm including ordered
writes **35–80 min**; concrete number preparation/refinement **30–75 min**,
likely shared with the callee work. These estimates overlap and are not proof
results. Continue proving until the restarted **10:17:51 UTC** cutoff; no early
fallback is taken because of the estimate.

[observed] Foreground monitored builds since 08:30:39 sample only recorded
owned descendants through libproc; their observed peak is below 2 GB. No
38-GB monitor stop occurred. An early resumed refactor accidentally overlapped
two targeted Lake jobs briefly; both finished, and all later jobs are serial.
`ps` remains sandbox-denied. No shared relation, compiler, frozen IR, tracked
source, staging/index state, commit, held-out input or remote service changed.

[inferred] Additional implementation choice: internal color-loop checkpoints
omit loop-header first-token flags while retaining both real frames, protected
reads, source bytes, safety and the same `PairedPath` trace. Header flags are
restored by the already-proved emit join. A first-token numeric/color cursor
may move before `seen` changes, so asserting header flags there is invalid.

## Resumed final result and integration

[observed] The representative identifier route closes in the shared relation,
under exactly the permitted `PreparedCalls` (emit/ident/vendor) and the named
`Callee.VendorRefines shapeProgram`, plus the existing emit/ident refinements.
`IdentifierClosed.identifier` proves its full joint route;
`IdentifierProjection.identifier_three_routes` projects that single witness to
progress, scalar values/sites and memory. Slash entry, direct identifiers,
vendor identifiers, punctuation invocation/refusal and emit/back edges have no
remaining lexical sub-row. Whitespace and comment also close.

[observed] Additional resumed milestones (UTC, from monitored build results):

| Milestone | Completed | Result |
| --- | --- | --- |
| Literal assembly at one-hour checkpoint | 08:59:25 | 2,924 jobs pass |
| Complete color arm, including both `at` calls and post/emit | 09:37:58 | `ColorClosed`, 2,893 jobs pass |
| String setup and return/emit tail | 09:40:08 | `StringTail`, 2,885 jobs pass |
| One paired string-loop rank induction | 09:44:55 | `StringLoop`, 2,888 jobs pass |
| Closing-quote body and actual loop break | 09:51:48 | `StringClose`, 2,895 jobs pass |
| Both actual string refusal executions | 09:58:29 | `StringFailure`, 2,898 jobs pass |
| Template setup, Option copies/refusal/success/emit | 10:08:17 | `TemplateTail`, 2,906 jobs pass |
| Prepared template-call/refinement assembly | 10:12:40 | `Axioms`, 4,802 jobs pass |
| Literal-return syntax soundness and final consolidated audit build | 10:16:09 | `Axioms`, 4,803 jobs pass |

[observed] At 10:16:23–10:16:24 UTC, direct execution of
`lake env lean -M 30000 S4Shape/V2/ScanJoint/Axioms.lean` passes:
**2,577 theorem cones**, including generated internal theorems, zero admissions.
All sixteen printed headline cones use only `propext`, `Classical.choice`,
`Quot.sound`. Every one of the 125 Lean modules in this directory is reachable
from this audit; their total is 10,869 lines, largest file 430 lines.

[observed] The assembly surface is `LiteralRows` in `Literal.lean`:

- `calls : PreparedCalls` — the brief's permitted emit/ident/vendor prepared
  call and resumed-caller relations.
- `number : Decimal.NumberInvocation` — the actual paired number helper call.
- `quoted.stringReturns : Quoted.StringLiteral.RefusalReturnSites` — only the
  literal pending-return classification for the two code-4 escape failures.
- `quoted.template : EmitRefines → Quoted.Template.Invocation` — the actual
  paired template helper call and resumed caller, including its ordered stores.

[observed] Decimal has closed routing, all numeric interiors, accepted-exponent
setup and both overflow/normal tails, plus emit. `Decimal.number_invocation`
derives its remaining execution field from `Callee.numberRow.Refines
shapeProgram` and `Decimal.NumberCalls`. Color is fully closed under the same
permitted emit calls. String has closed setup, one paired loop induction,
ordinary bytes, all six valid escapes, closing quotes and the real break,
both actual failure executions, and its return/emit joins. The failure
executions prove equal code 4 and cursor, safe paths, immutable memory,
protected cells and empty ordered store traces. They still need a proof that
their returned Segment endpoints have the literal `ret [4]` task.
`StringReturnSyntax.body_return_literal` proves that every syntactic return in
either finite body is that literal; connecting a given pending task to the
body's return syntax remains open. The shared code-4 return-site predicate
intentionally does not identify unique source ancestry (`ScanValues/ReturnSites.lean`).

[observed] Template scalar preparation and its complete post-call Option tail
are closed. Its remaining `Invocation` starts at the exact actual call and
returns matching tag/payload plus the resumed caller `Sync`, captured
coordinates and checked continuation. `Template.invocation_of_calls` derives
it from `Callee.templateRow.Refines shapeProgram` and `Template.Calls`:
prepared admission, resumption data, and ordered callee-store trace agreement.
The adapter uses the existing `ScanMemory.call_trace` on both actual returns.
These number/template callee obligations are **additional open rows**, not
results supplied as closed by the brief and not hidden in `PreparedCalls`.

[observed] `CalleeRows.literal_rows_of_callee_calls` assembles all scan fields
over those smaller named rows. `Canonical.semantic_rows_of_joint` fills the
three existing `SemanticRows` fields without changing shared files:

```lean
scanProgress := ScanJoint.scanProgress_of_subrows vendor scan
scanValues   := ScanJoint.scanValues_of_subrows vendor scan
scanMemory   := ScanJoint.scanMemory_of_subrows vendor scan
```

[observed] `Canonical.canonical_refines_of_joint vendor scan rootProgress
rootMemory` concludes exactly `Refines lexerS3 shapeImage.toArtifact`. The two
existing root rows remain explicit arguments; this is a conditional assembly,
not a parameter-free proof of all V2 routes.

[inferred] The representative-route criterion in the lane brief is met in its
stated permitted-hypothesis sense. The full scan still has the three additional
open obligations above. Shipping/continuation policy belongs to the
orchestrator; this lane does not choose V2-lite or claim the whole V2 proof.

## Remaining work and estimates

[inferred] Estimates are lane-minutes, not measured proof results:

| Open obligation | Precise surface | Estimate |
| --- | --- | --- |
| Number refinement/admission/resumption | `Callee.numberRow.Refines shapeProgram` + `Decimal.NumberCalls` | 30–75 |
| String pending literal return | `StringLiteral.RefusalReturnSites`; actual failure paths already proved; syntax lemma already proved | 20–50 |
| Template refinement/preparation/resumption/store traces | `Callee.templateRow.Refines shapeProgram` + `Template.Calls` | 45–100 |
| Root rows | Existing `rootProgress` and `rootMemory` arguments | Other lanes; not estimated here |

## Implementation choices and scope

[inferred] Choices beyond the brief: expose number/template invocation rows
explicitly and provide prepared-callee adapters; use phase-local read facts
inside numeric/string/color loops rather than false outer-header flags; split
color's finite acceptance cases into four sequentially imported batches to
bound elaboration memory; retain the string pending-site obligation rather
than weakening the existing exact return-site interface; provide an owned
canonical assembly adapter instead of editing shared `SemanticRows` sources.

[observed] All writes remain under `ScanJoint/`. No EntryPair was constructed;
no proof uses `CellMap.inouts` root equality. Frozen IR, S3, shared CellMap and
shared assembly files are unchanged. No commits, staging, stash, checkout,
reset, push, remote commands, agents or held-out inputs were used. Temporary
monitors and generators live in `/tmp`, outside the deliverable. The maximum
sampled owned RSS was **13,804,306,432 bytes**, in the finite color batches;
no 38-GB monitor stop occurred. Heap cap stayed `-M 30000`.

## Proof cutoff and final verification

[observed] Proof cutoff deadline: **2026-10-26 10:17:51 UTC** (2h15m after restart).
The final-phase `date -u` checkpoint was **10:17:59 UTC**.
No proof work continues after the cutoff. The last successful proof/audit build
finished at 10:16:09 UTC; the direct audit finished at 10:16:24 UTC. Closed and
open goals are recorded above. Final build, audit and repository verification
follow; no fallback or shipping-policy change is made here.


### Final verification commands

[observed] Lean commands below used the foreground `/tmp/sc-s4vscan-monitored.py`
wrapper with `LEAN_NUM_THREADS=1`; package builds retain `-M 30000`.

| Working directory | Command | Result |
| --- | --- | --- |
| `validator-s4shape/` | `lake build S4Shape.V2.ScanJoint.Axioms --log-level=error` | PASS, 4,803 jobs; all owned modules imported |
| `validator-s4shape/` | `lake env lean -M 30000 S4Shape/V2/ScanJoint/Axioms.lean` | PASS, 2,577 theorem cones, 16 standard-only printed headlines, zero admissions |
| `validator-s4shape/` | `lake build --log-level=error` | PASS, 4,710 jobs, 10:17:59–10:18:00 UTC |
| `validator-s4shape/` | `lake env lean -M 30000 S4Shape/V2/Axioms.lean` | PASS, 79 result cones, 27 encoding blocks, zero admissions, 10:18:14–10:18:16 UTC |
| `validator/` | `lake build --log-level=error` | PASS, 4,394 jobs, 10:18:55–10:18:56 UTC |
| `validator/` | `lake env lean -M 30000 Validator/S3/Axioms.lean` | PASS, 26,632 reachable declarations, 127 owned declarations, 1,501 kernel sources, zero admissions; 10:19:01–10:19:40 UTC |
| Repository root | `npm run check` | PASS, 7 budget categories; 22/22 caps regressions; issues pass; 127 LLP docs, 3,197 refs in 5,107 files, zero errors/unchecked; 4.83 seconds |
| Repository root | `git diff --check` and `git diff --name-only` | PASS, tracked diff empty |
| Repository root | Independent Python scope/import/line/whitespace/admission-token inspection | PASS, 125 Lean files; max 430 lines; every module reachable from lane audit; zero failures |
| Repository root | `git status --short` | Only `?? validator-s4shape/S4Shape/V2/ScanJoint/` |

[observed] The S3 command prints its pre-existing semireducible hostile-numeral
probe warning, then passes that rejection regression and the remaining audit.
No S3 source changed. Caps use tracked source inventory, so the orchestrator
must rerun `npm run check` after adding this directory; no staging was performed.
The reference checker itself walks the tree and already checked the new refs.

[observed] Development also ran targeted `lake build
S4Shape.V2.ScanJoint.<Module> --log-level=error` commands for identifier,
decimal, color, string and template roots. Failed intermediate elaborations
were corrected; none are counted as proved results. Final `Axioms` builds and
the direct audit cover every source listed below. The two diagnostic commands
`lake --help` and `lake env lean -M 30000 /tmp/sc-s4vscan-template-shape.lean`
passed; the latter printed only the two finite template post subtrees.

### Delivered file inventory

[observed] This untracked corpus includes the inherited files resumed after
the capacity interruption, not just files created during the resumed turn.
All paths below are relative to `validator-s4shape/S4Shape/V2/ScanJoint/`.
No file outside that directory is a deliverable change.

| File | Lines |
| --- | ---: |
| `Admission.lean` | 55 |
| `AllocRead.lean` | 39 |
| `Assembly.lean` | 81 |
| `Axioms.lean` | 58 |
| `CalleeRows.lean` | 16 |
| `Calls.lean` | 81 |
| `Candidate.lean` | 73 |
| `Canonical.lean` | 22 |
| `CheckedPath.lean` | 32 |
| `CheckedSelect.lean` | 27 |
| `ColorAccept30.lean` | 50 |
| `ColorAccept3Rest.lean` | 392 |
| `ColorAccept4.lean` | 430 |
| `ColorAccept6.lean` | 430 |
| `ColorAccept8.lean` | 430 |
| `ColorAcceptMacro.lean` | 35 |
| `ColorAcceptPoint.lean` | 105 |
| `ColorAcceptTotal.lean` | 201 |
| `ColorAtAtom.lean` | 126 |
| `ColorAtDirect.lean` | 101 |
| `ColorChecks.lean` | 29 |
| `ColorClosed.lean` | 81 |
| `ColorCode.lean` | 80 |
| `ColorCounter.lean` | 94 |
| `ColorFrozenCode.lean` | 69 |
| `ColorInvalid.lean` | 54 |
| `ColorInvalidCode.lean` | 40 |
| `ColorJoin.lean` | 70 |
| `ColorLoop.lean` | 144 |
| `ColorOrigin.lean` | 31 |
| `ColorPostCuts.lean` | 80 |
| `ColorPostPoint.lean` | 121 |
| `ColorPrefix.lean` | 64 |
| `ColorScalars.lean` | 46 |
| `ColorState.lean` | 109 |
| `Column.lean` | 108 |
| `Comment.lean` | 81 |
| `Commit.lean` | 104 |
| `Control.lean` | 85 |
| `ControlSelect.lean` | 36 |
| `ControlStep.lean` | 76 |
| `Decimal.lean` | 35 |
| `DecimalAfterCall.lean` | 100 |
| `DecimalCallPoint.lean` | 81 |
| `DecimalClosed.lean` | 18 |
| `DecimalEntry.lean` | 94 |
| `DecimalNoExponent.lean` | 87 |
| `DecimalNumber.lean` | 85 |
| `DecimalNumberCall.lean` | 44 |
| `DecimalOverflowCode.lean` | 94 |
| `DecimalOverflowStart.lean` | 75 |
| `DecimalPoint.lean` | 102 |
| `DecimalTailCode.lean` | 47 |
| `EffectCandidate.lean` | 73 |
| `Failure.lean` | 28 |
| `IdentCallCode.lean` | 62 |
| `IdentCandidate.lean` | 94 |
| `IdentCode.lean` | 103 |
| `IdentDirect.lean` | 149 |
| `IdentVendor.lean` | 58 |
| `Identifier.lean` | 62 |
| `IdentifierClosed.lean` | 47 |
| `IdentifierCode.lean` | 106 |
| `IdentifierDispatch.lean` | 82 |
| `IdentifierEntry.lean` | 160 |
| `IdentifierProjection.lean` | 15 |
| `IdentifierRouting.lean` | 117 |
| `Initialization.lean` | 101 |
| `KindJoin.lean` | 58 |
| `Literal.lean` | 48 |
| `Loaded.lean` | 112 |
| `Loop.lean` | 94 |
| `NondashRouting.lean` | 39 |
| `Punct.lean` | 109 |
| `PunctCall.lean` | 252 |
| `PunctEntry.lean` | 111 |
| `PunctEntryCode.lean` | 109 |
| `PunctInvoke.lean` | 109 |
| `PunctLeaf.lean` | 104 |
| `PunctRead.lean` | 100 |
| `PunctReadCode.lean` | 74 |
| `PunctResultCode.lean` | 75 |
| `PunctTail.lean` | 83 |
| `PunctTailCode.lean` | 66 |
| `Quoted.lean` | 40 |
| `QuotedCode.lean` | 45 |
| `QuotedEntry.lean` | 97 |
| `QuotedResidual.lean` | 14 |
| `ReadCandidate.lean` | 62 |
| `ReadPair.lean` | 76 |
| `Relation.lean` | 76 |
| `Routes.lean` | 25 |
| `Select.lean` | 51 |
| `Slash.lean` | 143 |
| `SlashCode.lean` | 81 |
| `State.lean` | 121 |
| `StringBodyCode.lean` | 40 |
| `StringBodyRow.lean` | 39 |
| `StringClose.lean` | 60 |
| `StringCloseCode.lean` | 26 |
| `StringCode.lean` | 53 |
| `StringEmpty.lean` | 72 |
| `StringEscape.lean` | 66 |
| `StringEscapeCode.lean` | 35 |
| `StringFailure.lean` | 113 |
| `StringFailureCode.lean` | 48 |
| `StringLoop.lean` | 127 |
| `StringLoopCode.lean` | 65 |
| `StringLoopRow.lean` | 61 |
| `StringLoopState.lean` | 63 |
| `StringNormal.lean` | 50 |
| `StringRefusalRow.lean` | 32 |
| `StringReturnSyntax.lean` | 86 |
| `StringSetup.lean` | 67 |
| `StringTail.lean` | 82 |
| `TemplateCalls.lean` | 37 |
| `TemplateCode.lean` | 41 |
| `TemplateInvocation.lean` | 28 |
| `TemplateSetup.lean` | 85 |
| `TemplateTail.lean` | 135 |
| `TemplateTailCode.lean` | 57 |
| `Trace.lean` | 30 |
| `Vendor.lean` | 173 |
| `VendorCode.lean` | 125 |
| `White.lean` | 94 |
| `SCANJOINT-NOTES.md` | This report and historical checkpoints |


[observed] Final rerun of `npm run check` after the report inventory: PASS,
22/22 regressions, issue formatting and LLP validation, 4.23 seconds. Final
independent inspection: 125 Lean sources, complete audit import coverage,
126 untracked deliverables (including this note), all in the owned directory;
tracked diff empty. All new sources are within the 1,500-line cap.

[observed] End checkpoint (`date -u`): **2026-10-26 10:23:21 UTC**. No commit made.

## Round 2

[observed] Round 2 closes the number and template execution rows over actual
prepared calls and their nested CallSites, and closes string literal return
classification. Exact interfaces, proof decisions, files, timestamps and
verification are in [V2-SCANJOINT-ROUND2-NOTES.md](V2-SCANJOINT-ROUND2-NOTES.md).
