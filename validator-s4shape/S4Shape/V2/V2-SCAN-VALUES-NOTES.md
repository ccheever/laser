# V2 scan_values lane

[inferred] Codex lane sc-s4vsv, 2026-10-26 UTC. This is a partial proof
handoff under the brief's explicit fallback. **The unconditional scan_values
row is not proved.** No assembly, frozen IR, compiler, public relation, existing
audit, or other lane's module was edited. No staging or commit was performed.

## Delivered assembly and exact residual statements

[observed] `ScanValues.lean` proves:

```lean
scan_values
  (returned : EmitRefines → IdentRefines → ScanReturnValues)
  (mutable : EmitRefines → IdentRefines → ScanMutableValues)
  (memory : EmitRefines → IdentRefines →
    MemoryAgrees LaserFragment.fn_934 shapeScan ScanPre scanWritesFor scanMutable)
  (emit : EmitRefines) (ident : IdentRefines) :
  ValuesAgree LaserFragment.fn_934 shapeScan ScanPre
```

[observed] The two scalar sub-rows use the original `AtEntries` quantifiers:
for every `af av c d`, `ScanPre af c`, `entries : EntryPair fn_934 shapeScan
(Public af) c d`, `SameCaller lexerS3 af av c.state.mem d.state.mem`, V2's
`InputContract`, `PoolsReady`, and **every** original `PairedRuns` witness:

- `ScanReturnValues`: `runs.frozenValues = runs.variantValues`.
- `ScanMutableValues`: for every name in `scanMutable`, the two exits'
  `frame.read state name` results agree. These are exactly `s@1319.ntok`,
  `s@1319.depth`, `s@1319.seen`, `s@1319.first`, `s@1319.second`, and
  `bad_col@1360`.

[observed] Both scalar sub-rows remain explicit hypotheses. The existing memory
row supplies the two exact execution effects through
`scan_value_effects_of_memory`; it is not proved again here. From these effects,
`scan_readonly_values` closes the five protected formals (`start`, `end`, `nref`,
`line`, `base`), and the existing `caller_cells_equal` closes every owned,
renamed caller/inout cell. All three components concern the same given runs.
No convenient execution witness is substituted for the universally quantified
runs.

[inferred] Residual estimates: return replay 30–90 lane-minutes; six mutable
scalar equalities 45–120. They share the missing body/loop replay, so a joint
attempt is approximately 90–210 minutes rather than an additive promise.
The independent scan-memory row has its existing budget; its effects need no
additional sub-row here. These estimates exceed the proof time remaining after
this lane's early reassessment.

## Closed reusable work

[observed] All twelve new Lean modules are imported by `ScanValues.lean` and
were kernel-built. Their exported proof cones pass the local 46-result audit.

| Module | Closed result |
|---|---|
| `ScanValueSubst` | Successful evaluation through the actual `Rewrite.subst`, including lazy Boolean folds, expression lists, predicates, and lanes. The supported form requires only the scalar and buffer dependencies actually mentioned by an expression. Malformed untyped executions are not asserted equivalent. |
| `ScanValueSupport` | Evaluation depends only on `Rewrite.exprNames`; a real cell write preserves expressions omitting that name, using `CellDistinct`. |
| `ScanValueAliases` | Actual `invalidate` preserves alias meanings; a legal forwarded assignment inserts its snapshot soundly. |
| `ScanValueMux` | Lazy `mux` evaluation needs only the selected branch. The three producer equality tests have explicit `MuxTests` hypotheses. Inactive gated propositions need no evaluation of their unselected expression. |
| `ScanValueChecks` | Every successful `purePrep` output is a check-only tree. `gateChecks` makes a flat check tree, preserves active/selected checks, and has an actual safe `Checked` execution retaining the complete state. `ChecksReady` is a logical predicate over existing `eval`, not a replacement executable semantics. |
| `ScanValuePrep` | An erased source assignment and target `skip` execute as actual one-step paths, retaining the substitution relation, bytes, and initialized bits. Source type checking is included. |
| `ScanValueCells` | Matching scalar assignments preserve the owned-cell renaming for inouts and private locals. Erased private assignments preserve all owned cells. Ownership is proved from the existing separation predicates, not from a `$` spelling convention. |
| `ScanValueTransport` | Exact transitions, paths, all four segment exits, and access safety transport between programs with equal layouts and agreement on every callee actually fetched. |
| `ScanValueHelpers` | Every lookup except the four changed functions is identical in F/V2. A frozen segment transports with its exact endpoint, fuel, safety, and immutable bytes when its fetched-call obligations hold. |
| `ScanValueFrozen` | S3's proved `scan_line_summary` supplies an exact finite frozen scan execution from `ScanPre`, retaining `ScanReturned`, safety, and immutability. Fresh entries successfully read only scalar formals; their empty substitution relation follows from `EntryPair`. |
| `ScanValueEntry` | Explicit buffer formal/constant descriptors and supported lengths agree at paired entries; successful entry expressions and predicates replay without assumptions on extra descriptors. |
| `ScanValues` | Exact conditional row assembly, protected-formal equality, caller-cell equality from effects, and scan parameter/result metadata through the constructor. |

## What remains open

[inferred] The missing central step is a bounded replay certificate for the
actual twice-applied `scanLocals` body: literal removal, forwarding, collapsed
predicate preparation and branch joins, compaction, outer/inner loop boundaries,
and the return paths. The generic lemmas above are components of that replay,
not a claim that `scanLocals` is semantics-preserving for arbitrary functions.
No whole-function `decide`, whole optimizer normalization, or heap-heavy identity
experiment was attempted.

[observed] `unchanged_function` proves only lookup identity. It does not prove
that `vendor_end`'s execution is unchanged: its nested `ident_end` call still
requires the changed-callee context. `CallsAgreeThrough` retains that obligation
at every actual pre-state. Similarly, `MuxTests` does not assume that `reprStr`
is injective; each relevant comparison must be justified by a certificate.

[inferred] `frozen_scan_run` selects S3's actual successful execution. Using its
postcondition on arbitrary `PairedRuns.frozenExit` still requires endpoint
identification within the replay. The early concern about `Segment`'s endpoint
scope check was not established as a counterexample; no interface defect or
new entry restriction is claimed.

## Interface requests

[inferred] No shared source edit has been made. Once the two scalar sub-rows
are available, the existing assembly's field can be filled with:

```lean
scanValues := S4Shape.V2.scan_values returnRow mutableRow memoryRow
```

[inferred] Here `memoryRow` is the **same** callback used for `scanMemory`,
not another hypothesis family. The two scalar callback types are the first two
parameters of `scan_values` above. This is a conditional assembly expression,
not an unconditional discharge. Alternatively, the orchestrator can expose the
two scalar callbacks in its existing semantic-row structure and call this
assembly there; the canonical `Refines` statement remains unchanged.

[inferred] For the next replay lane, a shared bounded constructor/rewrite
certificate, especially for concrete `Rewrite.same` decisions, would connect
these lemmas to the optimizer output. Replacing the producer comparison with a
proved constructor comparator is another option for its owner; this lane did
not change the producer or assume such a change.

## Verification and development ledger

[observed] All Lean commands ran in the foreground with `LEAN_NUM_THREADS=1`;
the lake configuration supplies a 30,000 MB heap limit. `ps -o pid,rss,command
-p $$` was denied by the sandbox. `/usr/bin/time -l` ran the local audit but its
resource statistics were denied (`sysctl kern.clockrate`); no measured peak RSS
is claimed. No process was detached, cache cleaned, base artifact deleted,
subagent spawned, remote command run, or held-out input inspected.

[observed] Final verification commands and results are appended below. Lake job
counts include cached dependencies; they are not theorem counts. All new files
remain untracked because staging was forbidden, so the orchestrator must rerun
`npm run check` after adding them.

[observed] Development commands included `lake build` of each module in the
table above. Initial runs failed while resolving namespace ambiguity, expression
matcher equations, Boolean simplification, explicit state types, recursive
predicate shape, and projection/indentation details. Each was corrected before
the final passing build. None of those failed runs is counted as proof evidence.
The scratch `lake env lean -M 30000 S4Shape/V2/raw/ScanProbe.lean` exited 1:
its runtime shape query printed 88 V2 locals and the expected outer prefix,
then three exploratory `#check` names were unavailable. The subsequent scratch
`... raw/Check.lean` exited 0 and inspected recursors/list lookup lemmas. These
probes are ignored and are not dependencies of the delivered proofs.

## Decisions and timestamps

[inferred] Decisions beyond the brief: use successful-evaluation refinement for
scalar substitution rather than claim malformed terms are equivalent; retain
explicit concrete comparison and fetched-callee obligations; share the memory
row's effects for protected formals/caller cells; provide generic local proof
components without changing the producer; stop the concrete replay attempt
when its remaining estimate exceeded the available proof budget. None of these
is attributed to ccheever.

[observed] `date -u` start: `2026-10-26T01:30:26Z`. Early reassessment and proof
cutoff: `2026-10-26T02:13:52Z` (43m26). Closed and open goals are recorded above;
remaining joint scalar estimate is 90–210 lane-minutes. Verification and handoff
continue after that cutoff. This attempt ends before its one-hour checkpoint;
the one-hour and two-hour milestones are therefore not reached, not fabricated.

[observed] Final command results (all paths below are relative to the indicated
package; module builds use `LEAN_NUM_THREADS=1` and `--log-level=error`):

| Verification command | Result |
|---|---|
| `lake build S4Shape.V2.ScanValueSubst` | Pass, 555 jobs; supported and unrestricted scalar evaluation proofs |
| `lake build S4Shape.V2.ScanValueSupport` | Pass, 556 jobs |
| `lake build S4Shape.V2.ScanValueAliases` | Pass, 557 jobs |
| `lake build S4Shape.V2.ScanValuePrep` | Pass, 557 jobs |
| `lake build S4Shape.V2.ScanValueCells` | Pass, 555 jobs |
| `lake build S4Shape.V2.ScanValueEntry` | Pass, 2,637 jobs; includes final Frozen build |
| `lake build S4Shape.V2.ScanValueChecks` | Pass, 558 jobs |
| `lake build S4Shape.V2.ScanValueMux` | Pass, 556 jobs before supported-substitution extension; rebuilt by final Checks |
| `lake build S4Shape.V2.ScanValueTransport` | Pass, 2,640 jobs |
| `lake build S4Shape.V2.ScanValueHelpers` | Pass, 2,643 jobs |
| `lake build S4Shape.V2.ScanValues` | Pass, 2,655 jobs; imports every delivered module |
| `lake env lean -M 30000 S4Shape/V2/raw/ScanValuesAudit.lean` | Pass; 46 result cones, zero admissions, only permitted standard axioms; exact conditional row type checked |
| `lake build S4Shape.V2.Axioms` in `validator-s4shape/` | Pass, 4,446 jobs; existing canonical package audit |
| Default `lake build` in `validator-s4shape/` | Pass, 4,446 jobs |
| `npm run check` at repo root | Pass, 5.36 s; 7 budget categories, 22/22 regressions, issue formatting, 127 LLP docs / 2,745 refs / 4,643 files, zero errors or unchecked refs |
| `git diff --check` | Pass |
| `git diff --exit-code -- validator showcase/lexer/fragment/ir validator-s4homes showcase/lexer/arm-d/image` | Pass; protected source/artifact trees unchanged |
| Independent Python new-source inventory | Pass; 12 Lean files / 1,193 lines, largest 208; zero cap, trailing-whitespace, tab, or final-newline errors |

[observed] The initial standalone `ScanValueFrozen` build failed on helper-name
resolution; the final Frozen module builds in the Entry and ScanValues cones.
The audit scratch file is an ephemeral verification command, not a new tracked
gate, registry, or process requirement. The `time -l` wrapper's unavailable
resource statistics do not affect its successful Lean audit result.

[observed] Default `LEAN_NUM_THREADS=1 lake build --log-level=error` in unchanged
`validator/` passed: 4,394 jobs; its final `Validator.S3.Axioms` job took 217 s.
The existing S3 admission/literal audit remains passing. A libproc/sysctl sample
at `2026-10-26T02:21:00Z` found no remaining Lean process for this worktree after
the foreground build completed; it does not supply a peak-memory measurement.
The additional independent forbidden-construct scan of the twelve new sources
also found no explicit `sorry`, `axiom`, or `native_decide`; the actual kernel
cone audit, not this textual scan, establishes the admission result.

[observed] Final repository-gate rerun passed in 6.26 s with the same counts; final
formatting/cap check passed for all 13 new files. End UTC: `2026-10-26T02:22:07Z`.
No commit or staging.

## Literal round

[inferred] Codex lane `sc-s4vsv`, 2026-10-26 UTC, over `90970c29`.
This round uses the quoted `shapeScan` and the frozen `fn_934` directly.
Decision 10 in the orchestrator's brief is [inferred] (orchestrator), not a
statement attributed to ccheever. No generator correctness checker is built.
Foundation remains empty; governing references are LLP 0002.003
§§11.5/11.7/11.8, `V2-QUOTE-NOTES.md`, and the lane brief.

[observed] Start (`date -u`): **2026-10-26 04:30:04 UTC**. One-hour checkpoint
is due 05:30:04. The stricter proof stop in the supplied lane context is
06:30:04 (two hours); the top-level 2h15 instruction would allow longer, so
this lane uses the earlier stop. Hard deadline: 07:00:04 UTC.

### Closed literal replay components

[observed] `ScanValues/ReturnSites.lean` kernel-pins the same eight actual
return coordinates in both bodies: success 0, number overflow 3, two escape
failures 4, unclosed string 5, template failure 6, and color/punctuation failures
7. `scan_return_values_of_sites` derives exact result-list equality for the
**given** `PairedRuns` from the smaller control-location row
`ScanReturnSitesMatch`. It does not assume or claim that the executions reach
the same site.

[observed] `ScanValues/LockstepScope{,Return}.lean` closes same-frame returned
endpoint uniqueness for both programs. A private cell absent from every live
frame remains absent through fresh allocation, forwarded inouts, returns and
ordinary steps. Executing the enclosing return removes the cursor cell from
all frames, so a later invocation cannot have the original frame.
`Lockstep.scoped_endpoints : Replay.ScopedEndpoints` uses the existing
`EntryPair` cell separation and `variantPrivateFresh`; the actual endpoint
frame equalities come from `ScanValueEffects`. No new entry restriction,
first-return assumption, budget bound or scope hypothesis remains.

[observed] `ScanValues/Replay.lean` reuses the existing `ScanProgress.Origin`,
`Sync`, `Header`, initialization and checked outer admission. Its finite
induction preserves exact return-site and mutable-read agreement at exits.
The natural success return is closed. The replayed runs are identified with
arbitrary supplied runs using the proved scope lemma and the supplied effects;
constructing a convenient execution alone is never used to establish the row.

[observed] `ScanValues/White{Code,}.lean` closes the whole whitespace route:
literal source load, collapsed preparation/fact, whitespace test, checked cursor
increment, actual continue transfer and synchronized decreasing header.
`ScanValues/Comment{Code,}.lean` closes the whole comment route: source load,
whitespace rejection, direct-expression `at` call, result comparison, break,
actual target/frozen annotation checks and the literal success return. All six
mutable reads agree. `Comment` uses the existing proved V2 `at` preparation and
call theorem through `IdentProof.range_read_exec_sound`; source contracts are
reused, not re-derived.

[observed] `ScanValues/Scalar.lean` closes the literal first/second assignment
cases and seen guard/increment. `classification_pair` supplies actual checked
executions in the independently allocated frozen and V2 frames with identical
post-state bundles, including seen counts greater than one.
`ScanValues/Column.lean` closes the full common diagnostic-column prefix,
including subtraction/addition, u32 conversion and unwrap. `column_pair`
executes both actual blocks and proves the same `bad_col` read.

[observed] `ScanValues/Commit{Code,}.lean` closes the whole shared scalar
continuation up to the actual pending emit call. `Commit.prepare_pair` reuses
S3's `ScanSplit.Commit.prepare` and evaluates the literal continuation to get
the same first/second/seen/state bundle. `Commit.prepared_arguments_equal`
proves equality of actual `evalList` scalar snapshots for the frozen argument
temporaries and V2's direct arguments. Callee entry/resumption is not asserted
by that theorem.

[inferred] Generic finite-path/control tools are isolated in modules whose
names say `Lockstep`: `Control`, `Endpoints`, `ReadEffect`, `Scope`,
`ScopeReturn`, and `Spine`. `Spine` reuses S3's syntactic spine relation and
only generalizes its path theorem. These tools reason about actual steps and
small literal certificates, not `Rewrite.scanLocals`.

### Exact remaining row interface

[observed] `ScanValues/Literal.lean` proves both scalar assemblies:

```lean
literal_scalar_rows (rows : ScanValues.TokenRows) (effects : ScanValueEffects)
  (emit : EmitRefines) (ident : IdentRefines) :
  ScanReturnValues ∧ ScanMutableValues

scan_values_literal (rows : ScanValues.TokenRows)
  (effects : EmitRefines → IdentRefines → ScanValueEffects)
  (emit : EmitRefines) (ident : IdentRefines) :
  ValuesAgree LaserFragment.fn_934 shapeScan ScanPre
```

[observed] `ScanValues.TokenRows` now has only these three residual callbacks:

```lean
identifier : EmitRefines → IdentRefines → Replay.Route ScanProgress.Identifier
decimal : EmitRefines → Replay.Route ScanProgress.Decimal
quoted : EmitRefines → Replay.Route ScanProgress.Quoted
```

[observed] Precisely, `Replay.Route select` quantifies over every existing
`ScanProgress.Origin o` and actual synchronized `BodyPoint o b`. On the selected
source byte/next-byte case it supplies either:

1. Two real finite safe paths to pending returns at one of the same eight
   literal sites, with equal reads of every `name ∈ scanMutable`; or
2. Two real finite safe paths to an existing synchronized `Header o`, with
   `b.cursor < next.cursor`.

[observed] The back-edge `Sync` retains the original exact formals, cell aliases,
public bytes/initialization, source resources, effects, pools and caller scopes.
The callbacks are local body transports, not renamed whole-function value
hypotheses. They are stronger than progress-only routes at early returns;
`Replay.Route.progress` forgets the extra scalar/site information, retaining
exactly the same execution witnesses.

[inferred] Remaining work estimates after the closed common prefixes/suffixes:

| Residual | Concrete remaining work | Lane-minutes |
|---|---|---:|
| `TokenRows.identifier` | Vendor/ident call preparation and resumed-state alignment, punctuation lookahead/result, branch joins and emit resumption | 45–90 |
| `TokenRows.decimal` | Numeric loop lockstep, number-overflow call, failure selector and commit/emit join | 60–120 |
| `TokenRows.quoted` | String escape loop, template call, color loop/refusal and commit/emit joins | 60–150 |

[inferred] These estimates overlap shared call-site infrastructure. A joint
remaining attempt is approximately **150–300 lane-minutes**, with substantial
uncertainty. The unconditional `scanValues` row, `ScanReturnValues` and
`ScanMutableValues` are **not closed**. No parameter-free refinement is claimed.

### Interface requests

[observed] No shared source has been edited. The orchestrator can use the
following exact replacement once the three token rows close:

```lean
import S4Shape.V2.ScanValues.Literal
scanValues := ScanValues.scan_values_literal rows
  (fun emit ident => scan_value_effects_of_memory (scanMemory emit ident))
```

[observed] The memory callback is the same one used for `scanMemory`.
Besides the three displayed token-route residuals, `ScanValueEffects` is the
only external premise; it comes from the memory lane, as requested.
`ScanValues.scan_progress_literal rows` also fills `scanProgress` using the
same witnesses. Independently, the progress lane can reuse
`White.whitespace.progress` and `Comment.comment.progress` to close its two
corresponding `BodyRows` fields without assuming the other token callbacks.

[inferred] Common call-site work should reuse `Commit.prepare_pair`,
`Commit.prepared_arguments_equal`, the diagnostic-column pair and the existing
emit/ident refinements. The remaining alias-sensitive obligations are prepared
callee `EntryPair`/admission, actual return assignment and resumed caller
alignment; neither lookup equality nor scalar argument equality supplies those
facts. No shared callee module was changed.

[inferred] Decisions beyond the brief: reuse the already integrated outer
`Sync` rather than duplicate a checkpoint relation; prove generic no-reentry
from one private marker cell; share the stronger route proofs with progress by
forgetting scalar/site conjuncts; lift the existing V2 at-call executor for the
comment route; isolate kernel certificates with the existing symbolic executor
and small control composition lemmas. All are implementation choices, not
human-ratified language decisions.

### Verification and UTC ledger

[observed] At **2026-10-26 05:14:13 UTC**, the literal row assembly, both complete
whitespace/comment routes, same-scope uniqueness, diagnostic-column replay,
classification/seen and common pre-emit replay/argument equality had passed
targeted builds. Punctuation depth certificates had also passed; their paired
execution wrappers were being checked. The three token-route residuals above
remain open. Final verification and milestone records follow below.

[observed] Proof-source cutoff (`date -u`): **2026-10-26 05:19:01 UTC**.
This is an early reassessment, before the one-hour milestone. All intended
local components build; `Depth.opening_pair` and `Depth.closing_pair` now
execute the real frozen and literal guarded depth blocks with the same result,
including a close at zero. Final targeted build of the complete new cone:
`lake build S4Shape.V2.ScanValues.Literal`, **PASS, 2,741 jobs**, completed
05:19:15 UTC. It imports all eighteen new modules.

[inferred] The joint remaining three token-route estimate (150–300 minutes)
exceeds the 71 proof-minutes then available before the stricter two-hour stop.
The lane therefore switches to the brief's proved-assembly fallback and final
verification instead of starting another incomplete route. This is a lane
scope decision, not a claim that either original scalar residual is closed.

[observed] A site tag certifies the endpoint's pending return literal; the two
escape-4 sites and the two refusal-7 sites share their respective pending-task
predicates. `AtReturnSite` does **not** recover unique trace ancestry from two
syntactically identical returns. Only the exact pending literal/evaluation
agreement is used by the scalar theorem.

### File inventory and completed checks

[observed] Eighteen new Lean modules under `S4Shape/V2/ScanValues/`:
`ReturnSites`, `Replay`, `Literal`, `WhiteCode`, `White`, `CommentCode`,
`Comment`, `Scalar`, `Column`, `Depth`, `CommitCode`, `Commit`,
`LockstepControl`, `LockstepEndpoints`, `LockstepScope`,
`LockstepScopeReturn`, `LockstepReadEffect`, and `LockstepSpine` (all `.lean`).
The only modified pre-existing file is this notes file. New Lean sources total
**2,012 lines**, maximum **206 lines/file**. No shared assembly, other family's
source, frozen IR, lowering/compiler, S3 image or repository configuration was
edited. HEAD was independently read as `90970c29`.

[observed] Positive verification:

| Command | Result |
|---|---|
| `lake env lean -M 30000 S4Shape/V2/raw/ScanLiteralProbe.lean` | PASS; two ignored literal/frozen syntax dumps, one unused-variable warning |
| Targeted `lake build --log-level=error S4Shape.V2.ScanValues.<Module>` for the delivered components | PASS in the final `Literal` import cone; all eighteen new modules included |
| `lake build S4Shape.V2.ScanValues.Literal` | PASS, 2,741 jobs; all final-source replay/assembly proofs |
| `lake env lean -M 30000 S4Shape/V2/raw/LiteralValuesAudit.lean` | PASS at 05:20:13 UTC; 287 theorem cones, zero admissions, only `propext`, `Classical.choice`, `Quot.sound`; exact scalar/progress assembly signatures checked |
| `npm run check` | PASS, 5.96 s; seven budget categories, 22/22 regressions, issues valid, 127 LLP docs / 2,973 refs / 4,881 tracked files, zero errors/unchecked |
| Independent Python inventory/import/cap/whitespace/construct checks | PASS; all 18 new module dependencies resolve, each under cap; no added `sorry`, `axiom`, `native_decide`, unsafe declaration or trailing whitespace |
| `git diff --check` | PASS |
| `git diff --exit-code -- validator validator-s4homes showcase/lexer/fragment/ir showcase/lexer/arm-d/image` | PASS; protected trees unchanged |

[observed] Development failures were corrected before the final positive checks:
initial namespace/Env ambiguities, record-update inference, Bool simplification,
function-symbol lookup certificates and exact `u64`/singleton conversion; two
large simplifier terms reached kernel recursion limits. Increasing one recursion
limit did not fix the latter, so the proofs were restructured into bounded
control certificates. The corrected whitespace certificate checks in about
1.3 seconds. No whole-function normalization or generator theorem was attempted.
The scratch audit initially had ambiguous unqualified names and an untyped
counter; its corrected exact-type/cone audit passes. No failing result is
counted as positive evidence.

[observed] `ps` was sandbox-denied. The ignored foreground runner instead
sampled its launched process tree with `libproc` once per second. During proof
development it recorded a maximum sampled resident size of **6,821,675,008 bytes (6.82 GB)** in the failed
recursion-limit attempt. It interrupts at 38 GB; no interruption triggered.
All Lean commands use `LEAN_NUM_THREADS=1` and the existing 30,000 MB heap cap;
direct Lean commands explicitly use `-M 30000`. No detached job, cache deletion,
subagent, remote command, held-out input, staging/index mutation or commit was
used. Temporary probes, logs and the monitoring runner remain under ignored
`S4Shape/V2/raw/`.

[observed] Repository checks see tracked files. The new modules remain
untracked because the lane must not stage; the orchestrator must rerun the gate
after adding them. The standalone cone/type audit and independent source checks
above include the new files now.

### One-hour checkpoint

[observed] Recorded with `date -u` at **2026-10-26 05:30:13 UTC** (start +
1h00m09s), during final serial verification. Closed: return-literal certificates,
same-frame endpoint uniqueness, outer entry/admission/natural return,
whitespace/comment routes, diagnostic column, first/second/seen, paired guarded
punctuation depth updates, shared pre-emit continuation and scalar argument
snapshots, both scalar-row assemblies, and the progress-forgetting assembly.
All eighteen new modules are kernel-checked; 287 theorem cones have only the
permitted axioms and no admission. Repository and independent source checks
pass. Open: the three `TokenRows` callbacks and therefore both unconditional
scalar rows/the requested `SemanticRows.scanValues` field.

[inferred] Revised remaining proof estimate is unchanged at **150–300
lane-minutes jointly** (per-callback estimates above); no smaller estimate is
inferred from passing syntax certificates. Final verification estimate:
**5–15 minutes** for the existing default static-proof graph and unchanged S3
audit, with source already stable. The default V2 build has passed validation
and allocation and is checking bounded lowering. Proof work stopped at
05:19:01; it will not resume during verification. The two-hour proof-stop and
2h15 milestones have not been reached.

### Final package verification

[observed] The default V2 package command `lake build` passed **4,657 jobs**,
from **2026-10-26 05:20:22 UTC** to **05:58:12 UTC**. Its canonical audit checked
**79 result cones and 27 encoding blocks**, with zero admissions and five
explicit semantic row families. This default target does not import the new
literal-value cone, which was separately built and audited above. The default
build took 37m50s, exceeding the one-hour checkpoint's inferred 5–15 minute
verification estimate; existing lowering/resolution certificates were rebuilt.
No source change or failure resulted from that longer verification.

[observed] The unchanged S3 package default `lake build`, run in `validator/`,
passed **4,394 jobs** from **05:58:15 UTC** to **05:58:17 UTC**. The replayed S3
audit reports zero admitted declarations, **26,632 reachable declarations** with
no project overrides, **127 owned declarations** with no direct admissions or
added axioms, and **1,501 Lean sources** checked. The frozen specification,
S3 implementation/image and arm-(d) sources remain unchanged.

[observed] The largest sampled resident size across completed monitored
commands is now **24,991,973,376 bytes (24.99 GB)**, in the successful V2 default
build. No 38 GB interrupt triggered. The proof-development maximum remains
6.82 GB, as recorded above. The S3 default check reused its existing cache.

[observed] Outcome: the fallback assembly is proved over exactly the three
named token-route residuals and the memory-supplied effects premise. Both
unconditional scalar rows and the requested unconditional `scanValues` field
remain open. The shared canonical assembly was not edited. There is no commit
or staging operation. The orchestrator must add the eighteen new files before
rerunning the tracked-file repository gate.

[observed] Final repository gate `npm run check`: **PASS, 4.80 seconds**;
seven budget categories, **22/22 regressions**, valid issues, **127 LLP docs /
2,973 references / 4,881 tracked files**, zero errors and unchecked references.
Final `git diff --check` and the protected-tree `git diff --exit-code` both
pass. Independent source checks still cover all eighteen untracked modules.
The tracked-file gate will need another run after the orchestrator adds them.

[observed] End/handoff timestamp (`date -u`): **2026-10-26 06:00:02 UTC**.
One-hour checkpoint: **05:30:13 UTC**; proof-source cutoff: **05:19:01 UTC**.
The two-hour (06:30:04) and 2h15 (06:45:04) milestones were not reached:
this lane ended earlier with the proved fallback and completed verification.
