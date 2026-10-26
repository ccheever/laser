# V2 scan_memory lane

[observed] The **Literal round** section below supersedes this historical
three-field `Rows` boundary. `FrozenReturnMatches` is now proved; the cell row
has been reduced to five readonly formals. The full semantic row remains open.

[observed] Start: `2026-10-26T01:30:35Z` (`date -u`). Proof work stopped at
`2026-10-26T01:54:12Z`; final verification began immediately afterwards.
This attempt ended before its one-hour reassessment and two-hour proof cutoff.
No one-hour or two-hour checkpoint is claimed.

[observed] **The scan_memory row is not closed.** The delivered theorem is
`S4Shape.V2.scan_memory : ScanMemory.Rows → EmitRefines → IdentRefines →
MemoryAgrees fn_934 shapeScan ScanPre scanWritesFor scanMutable`.
It is a proved assembly over three smaller, explicit propositions. The audit
checks 20 proof cones with zero admissions and only `propext`, `Classical.choice`
and `Quot.sound`. No parameter-free scan refinement is claimed.

## Closed work

[observed] Sources are the seven new Lean modules listed below.

| Module under `S4Shape/V2/` | Result |
|---|---|
| `ScanMemory/Trace.lean` | Typed, nonwrapping byte-store traces, allowing different read events and sites; exact byte/initialization replay; matched traces preserve pointwise public agreement; each store is backed by an actual access delta; a log bound yields a model bound; bounded traces imply the complete `ByteEffect`. |
| `ScanMemory/Steps.lean` | Every actual safe IR step, path and returned segment yields such a trace. Reuses S3's source-call/return and scalar-memory inversion. Includes lane loads/stores. Actual steps and segments preserve monotonic allocation counters. |
| `ScanMemory/Frozen.lean` | Reuses `scan_line_summary a (helper_summaries a)` to obtain an actual frozen run, checked access safety, immutability and the complete frozen footprint from `ScanPre`. Proves `scanWritesFor` equals that contract's mathematical range. Its extracted stores are bounded by the S3 contract. |
| `ScanMemory/Surface.lean` | Proves no-direct-store/callee-whitelist preservation through substitution, pruning, forwarding, pure predicate preparation, gating, collapsing, compaction and both `scanLocals` passes. The exact frozen body is kernel checked; the optimized body is not normalized. |
| `ScanMemory/Assembly.lean` | All actual paired runs preserve caller stacks, monotonic counters and initially true initialization bits. Assembles exact public byte/initialization equality and both full effects from the three residuals below. |
| `ScanMemory.lean` | Public conditional row theorem with the exact requested `MemoryAgrees` conclusion. |
| `ScanMemory/Axioms.lean` | Pins the conditional theorem type and checks all 20 selected proof cones for nonstandard axioms/admissions. It is an optional lane module, not a new gate or default target. |

[observed] `scan_surface` certifies that the scan has no direct scalar or lane
stores and calls only `at`, `vendor_end`, `ident_end`, `number_overflows`,
`template_end`, `punct` and `emit`. Thus the remaining memory simulation must
handle byte effects inside callees, including template scratch. It cannot
ignore unchanged `vendor_end` calling changed `ident_end`.

[observed] A runtime constructor dump, outside the trusted proof, reports
88 V2 scan locals and 18 program functions. The ignored diagnostic files are
`validator-s4shape/raw/scan-memory/{ScanDump.lean,scan-v2.txt,dump.log}`.

## Exact remaining subrows

[observed] All three definitions are in `ScanMemory/Assembly.lean`.
`AtEntries` and `PairedRuns` are the existing V2 definitions, including the
unchanged `ScanPre`, paired frames/cells/buffers, `SameCaller`, V2 input contract,
pool readiness, and the same actual executions used by the other row families.

```lean
def FrozenReturnMatches : Prop :=
  AtEntries LaserFragment.fn_934 shapeScan ScanPre
    (fun af av c d _ =>
      ∀ runs : PairedRuns LaserFragment.fn_934 shapeScan af av c d,
        ∃ frozen : FrozenRun af c, runs.frozenExit = frozen.exit)

def StoreTracesMatch : Prop :=
  AtEntries LaserFragment.fn_934 shapeScan ScanPre
    (fun af av c d _ =>
      ∀ runs : PairedRuns LaserFragment.fn_934 shapeScan af av c d,
        ∃ ws, Trace c.state runs.frozenExit.state ws ∧
          Trace d.state runs.variantExit.state ws)

def VariantCellFrame : Prop :=
  AtEntries LaserFragment.fn_934 shapeScan ScanPre
    (fun af av c d _ =>
      ∀ runs : PairedRuns LaserFragment.fn_934 shapeScan af av c d,
        CellEffect shapeScan d runs.variantExit scanMutable)

structure Rows : Prop where
  frozenReturn : FrozenReturnMatches
  storeTraces : EmitRefines → IdentRefines → StoreTracesMatch
  variantCells : EmitRefines → IdentRefines → VariantCellFrame
```

[observed] `FrozenRun` contains actual returned execution, safety, immutability
and the full S3 effect. `CellEffect` contains only: restored frame; cells beyond
the final allocation counter remain `none`; old cells outside the entry frame
remain unchanged; and formal parameters outside `scanMutable` retain their exact
entry values. Caller-stack equality, counter monotonicity, byte framing,
initialization and actual-write bounds are derived elsewhere, not hidden in it.

[inferred] Remaining estimates, in lane-minutes:

| Residual | Estimate | Main missing argument |
|---|---:|---|
| `FrozenReturnMatches` | 20–60 | Scope-local return/endpoint identification for the arbitrary `Segment` quantified by `PairedRuns`, rather than only existence of the contract's witness. No such universal identification lemma was found or assumed. |
| `EmitRefines → IdentRefines → StoreTracesMatch` | 60–150 | Simulation of both local cleanup passes through the scan's control flow and actual call snapshots, preserving emit and template store payloads, including vendor's nested ident call. |
| `EmitRefines → IdentRefines → VariantCellFrame` | 30–75 | V2 frame/fresh-cell and protected caller/formal preservation across the same actual execution. |

[inferred] Revised total: approximately 110–285 lane-minutes, with possible
shared work with scan progress/values. These are estimates, not proof results.
The missing simulation of aliases/control/call snapshots was not replaced by
equal final scalar values, a loose helper contract, or an assumed execution.

## Interface requests

[observed] No shared file was changed. After proving `memoryRows :
S4Shape.V2.ScanMemory.Rows`, the orchestrator can import `S4Shape.V2.ScanMemory`
and fill the existing `SemanticRows` field with:

```lean
scanMemory := S4Shape.V2.scan_memory memoryRows
```

[observed] This is an exact type match, but it does not discharge the row until
the three `memoryRows` fields are proved. The existing package audit/default
targets are unchanged. To include this new conditional assembly in the shared
audit, import `S4Shape.V2.ScanMemory.Axioms`, or add its selected cones to the
existing audit; no new gate is requested.

## Decisions and limits

[inferred] Lane decisions beyond the brief: represent memory as typed store
payloads with real access prefixes and separate cell obligations; retain an
explicit frozen endpoint-identification subrow because `PairedRuns` quantifies
over arbitrary returned segments; certify the memory surface by generic cleanup
preservation; expose the three residuals as hypotheses instead of an admission.
These are this lane's choices, not confirmed statements by ccheever.

[observed] Only the seven new proof modules and this note are deliverables.
No frozen IR, S3 proof/audit, compiler, shared V2 interface, package configuration,
deployment literal, timing harness or held-out input was changed. No staging,
commit, reset, remote command, subagent, detached process, cache deletion or clean
was used. All Lean commands were sequential, foreground, `LEAN_NUM_THREADS=1`,
and subject to the existing 30,000 MB heap limit. `ps` was sandbox-denied; there
is no measured RSS claim and no observed 40-GB event. No whole-function optimizer
or compilation normalization was attempted.

## Verification and UTC milestones

[observed] Recorded with `date -u`:

| UTC | Milestone |
|---|---|
| `2026-10-26T01:30:35Z` | Start. |
| `2026-10-26T01:44:07Z` | Conditional row assembly built. |
| `2026-10-26T01:50:28Z` | Both cleanup passes' no-store/callee certificate built. |
| `2026-10-26T01:54:12Z` | 20-cone audit built; proof work stopped. |
| `2026-10-26T01:55:24Z` | Default sibling build passed. |
| `2026-10-26T01:55:41Z` | Independent new-source inventory and whitespace/cap check passed. |

[observed] Lean commands below run in `validator-s4shape/` with
`LEAN_NUM_THREADS=1`; development builds were repeated after fixes. Job counts
include cached dependencies, not numbers of newly proved facts.

| Command | Result |
|---|---|
| `lake build S4Shape.V2.ScanMemory.Trace --log-level=error` | Pass, 640 jobs in its standalone build. |
| `lake build S4Shape.V2.ScanMemory.Steps --log-level=error` | Pass, 649 jobs in its initial standalone build; final monotonic-counter additions rebuilt successfully by the row target. |
| `lake build S4Shape.V2.ScanMemory.Frozen --log-level=error` | Pass, 2,703 jobs in its standalone build. |
| `lake build S4Shape.V2.ScanMemory.Surface --log-level=error` | Pass, 548 jobs. |
| `lake build S4Shape.V2.ScanMemory --log-level=error` | Pass, 2,706 jobs after the final proof changes. |
| `lake build S4Shape.V2.ScanMemory.Axioms --log-level=error` | Pass, 2,707 jobs; 20 cones, zero admissions, three explicit residual subrows. |
| `lake env lean -M 30000 S4Shape/V2/ScanMemory/Axioms.lean` | Pass; prints only the standard three axioms for the row assembly, frozen witness, surface certificate and basic effects. |
| `lake env lean -M 30000 raw/scan-memory/ScanDump.lean` | Pass; diagnostic constructor export, 88 scan locals / 18 functions. |
| Default `lake build --log-level=error` | Pass, 4,446 jobs. |
| Default `LEAN_NUM_THREADS=1 lake build --log-level=error` in unchanged `validator/` | Pass, 4,394 jobs, including `Validator.S3.Axioms` (98 seconds). |
| `npm run check` from repository root | Pass in 5.65 seconds: seven budget categories, 22/22 regressions, issue format, 127 LLP documents / 2,740 references / 4,638 files, zero errors or unchecked references. |
| Inline Python inventory of the new sources | Pass, seven Lean modules / 757 lines; largest 190 lines; no trailing whitespace or prohibited proof construct detected. |
| `git diff --check` | Pass; new untracked sources are independently covered by the inventory. |
| `git diff --exit-code -- validator showcase/lexer/fragment/ir validator-s4shape/S4Shape/V2/{Local,FunctionSplit,Attempt,Axioms}.lean validator-s4shape/lakefile.toml` (paths expanded in the actual command) | Pass; frozen/base/shared sources unchanged. |

[observed] Initial development builds failed on implicit-name collisions,
inductive parameters, Bool expression precedence, simplification of Option
preparation, a protected constructor name, explicit starting configurations,
postcondition projection and a consumed local proof. Each was corrected before
the final successful builds. None is counted as a passing verification.

[observed] Final verification recorded at `2026-10-26T01:57:38Z`: S3's unchanged
default and audit pass; repository checks pass. The repository gate sees tracked
files only; staging is forbidden in this lane, so the orchestrator must rerun it
after adding these deliverables. The seven new modules were built explicitly
and independently checked for source caps and whitespace.

[observed] Lane end (`date -u`): `2026-10-26T01:58:18Z`. No staging or commit.

## Literal round

[observed] Lane `sc-s4vsm`, Codex, started at **2026-10-26 04:30:06 UTC**
(`date -u`), based on the quoted-literal integration. The one-hour reassessment
is due 05:30:06; the stricter two-hour proof stop in the brief is 06:30:06;
the hard deadline is 07:00:06 UTC. No shared module, frozen source, deployment
artifact, index or branch has been changed. Foundation is empty. This worktree's
LLP ends at §11.8 decision 6; decisions 9 and 10 are the orchestrator's
[inferred] instructions in the brief, not statements attributed to ccheever.

### Proved results

[observed] A combined component audit passed at **05:07:19 UTC** (date reading
immediately after the build). The following are proved without admissions:

- `frozen_return_matches : FrozenReturnMatches`. Its field is removed from
  `ScanMemory.Rows`; assembly now supplies it internally from S3.
- `ControlOrder.returned_segment_unique` for **any** program, statement and
  caller stack, with no equal-frame or first-return premise. A successful
  interpreter step strictly decreases a nested lexicographic order on actual
  saved continuations. The first saved loop rank supplies the decrease at a
  back edge. Executing a return pops a continuation which cannot reappear below
  an active frame. This is not inferred from determinism alone.
- `ControlOrder.returned_segment_values` and `prefix_bound_of_return`.
  `call_cut_of_refines_to_return` (namespace `ScanMemory`) lifts the
  existing callee substitution API to a pending enclosing return, removing its
  earlier global-halt-only limitation. The resumed relation must retain the
  enclosing caller stack; this is a local replay invariant, not a new entry
  assumption.
- `segment_frame` and `variant_frame`: the actual returned segment restores
  the entry frame. The generic theorem requires a nonempty result list; scan's
  literal result metadata discharges it.
- `segment_cells` and `variant_cells`: fresh cells above the final allocation
  counter remain absent, and every older cell outside the entry frame remains
  unchanged. The proof tracks the active frame and its nested callers, leaving
  arbitrary callers below the scan scope untouched. It reuses S3's real
  allocation/argument/return inversion; it assumes no global caller-cell bounds.
- `variant_cell_frame : VariantReadonly → VariantCellFrame`. Only preservation
  of the five readonly formals remains from the original four-clause cell row.
- `emit_store_traces`: the exact frozen and literal V2 emit executions have
  the same ordered typed payloads, including the suppressed case. The four
  stores are `start`, `end`, `line`, `col_kind`; source sites may differ. Existing
  symbolic executions expose the exact access log as well as bytes. Return
  uniqueness transfers these models to arbitrary paired segments.
- `step_silent_trace`: each actual non-store transition has an empty write
  trace, including loads, scalar updates, structured control, call entry and
  result assignment. The literal head certificate `storeHead c = false` can be
  discharged directly for each replayed statement.
- `emit_call_traces`: allocation, the proved emit body and explicit return
  form one matching memory chunk. `CallLockstep.traces` composes these chunks
  with independently stuttering non-store steps and matched template calls.

[observed] Between the 05:07:19 and 05:12:57 UTC date readings, a foreground
direct audit checked **46 proof cones**
with zero admissions. All printed semantic/endpoint/trace headlines use only
`propext`, `Classical.choice`, `Quot.sound`; the surface certificate uses only
`propext`. Recorded PID 51497, elapsed 0.772 s, child peak RSS 1,563,344,896 bytes.
`ps` is sandbox-denied; this is a measured audit peak, not a claim about all
earlier processes. Every Lean invocation remains foreground, sequential,
`LEAN_NUM_THREADS=1`, with the existing 30,000 MB heap limit.

[observed] A later sandbox-permitted fallback uses the installed SDK's
`proc_pid_rusage`/`proc_listchildpids` API from Python, reading only the recorded
Lake PID 60725 and its children. At **05:42:49 UTC** its one child used
6,114,410,496 RSS bytes. A subsequent 55-second foreground watch recorded
28 samples, at most one Lean child per sample, peak **7,709,687,808 bytes**;
it would interrupt the recorded parent above 38 GB, and did not trigger.
Samples are in ignored `raw/final-s4-rss.jsonl`. This does not retrospectively
assert a sampled peak for earlier builds.

### Exact current residuals

[observed] The direct assembly remains the exact canonical field type:

```lean
scan_memory : ScanMemory.Rows → EmitRefines → IdentRefines →
  MemoryAgrees LaserFragment.fn_934 shapeScan ScanPre scanWritesFor scanMutable

structure ScanMemory.Rows : Prop where
  storeTraces : EmitRefines → IdentRefines → StoreTracesMatch
  variantReadonly : EmitRefines → IdentRefines → VariantReadonly
```

[observed] `StoreTracesMatch` retains its original statement over the same actual
`PairedRuns`. `VariantReadonly` is precisely:

```lean
AtEntries LaserFragment.fn_934 shapeScan ScanPre
  (fun af av c d _ => ∀ runs : PairedRuns LaserFragment.fn_934 shapeScan af av c d,
    ∀ name ∈ shapeScan.params.flatMap paramNames, name ∉ scanMutable →
      runs.variantExit.frame.read runs.variantExit.state name = d.frame.read d.state name)
```

[observed] `readonly_of_rows` (namespace `ScanMemory`) reduces this to
`ReadonlyRows.finish/start/refusals/line/base`, each with the exact statement
`VariantReadonlyAt name` on respectively `end@1289`, `start@1300`,
`s@1319.nref`, `s@1319.line`, `s@1319.base`. These five preservation claims are
not asserted as proved.

[inferred] For the five independently named readonly subrows, the estimates
are `finish` 2–5, `start` 2–5, `refusals` 2–8, `line` 2–8, `base` 2–8
lane-minutes once shared literal call/control replay is available. These sum
to the rounded 10–35-minute combined estimate below, not an additional task.

[observed] A smaller call-replay assembly is also proved:

```lean
structure ScanMemory.ReplayRows : Prop where
  calls : EmitRefines → IdentRefines → ScanCallAlignment
  templates : TemplateStoreTracesMatch
  readonly : EmitRefines → IdentRefines → VariantReadonly

ScanMemory.scan_memory_of_replay : ReplayRows → EmitRefines → IdentRefines →
  MemoryAgrees LaserFragment.fn_934 shapeScan ScanPre scanWritesFor scanMutable
```

[observed] `ScanCallAlignment` requires a `CallLockstep` from the actual two
body-entry tasks to the two actual returned endpoints. Its constructors permit
only actual non-store steps, or whole prepared emit/template calls with their
actual segments and explicit returns. Each call retains the original
`PreparedPair`, including `EntryPair.memory`, exact helper precondition,
`SameCaller`, target input contract and pools. It assumes no final byte equality,
effect, or matching store payload. Emit payload matching is closed above.
`TemplateStoreTracesMatch` is `AtEntries fn_947 fn_947 Callee.TemplatePre`,
quantifying over the actual paired template runs and asserting existence of the
same `ws` in their two `Trace`s. It is stronger than endpoint-only helper
refinement and remains open.

[inferred] Remaining estimates, assuming reuse of the other active lanes'
scalar/control replay:

| Residual | Lane-minutes | Required work |
|---|---:|---|
| `ScanCallAlignment` | 35–90 | Align the literal token routes and prepared emit/template snapshots; pure predicates, ident and vendor's nested ident may stutter without memory writes. |
| `TemplateStoreTracesMatch` | 20–50 | Preserve the write trace through unchanged template execution, including frame calls and its two direct scratch-depth store sites. |
| `VariantReadonly` | 10–35 | Retain the five protected reads through the same replay, using emit's readonly-formal effect at each admitted call. A separate generic effect checker is not being built. |

[inferred] Total **65–175 lane-minutes**, with shared route progress expected
to reduce duplication. These are estimates, not proof results. A standalone
proof of the readonly row without the shared route replay could cost more.

### Route integration

[observed] `RouteReplay.lean` proves another exact assembly directly from the
existing synchronized scan headers and five per-instance token-route callbacks.
The `RouteReplay.Rows` fields have the same selectors and emit/ident premises
as `ScanProgress.BodyRows`. Back edges retain the **existing** `Header.Sync`,
which already contains public bytes and both full effects. At an early return,
`RouteReplay.Finished` retains actual pending returns plus exactly:

1. public bytes/initialization agree;
2. target `ByteEffect (scanWritesFor o.af o.frozen)` from the original entry;
3. the five target readonly formal reads equal their original entry reads.

[observed] `RouteReplay.natural_finish` discharges all of these at the natural
return from the existing `Sync`; no new body proof is needed there. The proved
`RouteReplay.memory_of_routes` supplies the full frozen effect from S3 and all
other target cell clauses from this lane's generic lemmas. Endpoint uniqueness
then transfers the constructed executions to every arbitrary `PairedRuns` in
the public field. No successful target execution is added to the entry predicate.

[observed] `RouteReplay.progress_of_routes` erases the extra memory facts and
proves the existing progress row from the same route witnesses.
`finish_of_read_effects` discharges returned memory facts from two read-only
local effects, while permitting updates to private scalar temporaries.

[observed] `LiteralRoutes.lean` further reduces the two read-only routes to
target-only prefix callbacks. `TargetWhitespace` exactly matches the progress
lane's current `ScanProgress.target_whitespace` result. A direct Lean example
checked that assignment using a temporary read-only symlink overlay of the
sibling's already built `Scan/Whitespace.olean` and this lane's modules. The
example passed; its axiom report contains only the standard three. No sibling
source, object or configuration was changed or copied into the canonical source
tree; the package has no dependency on that temporary overlay.

[observed] `TargetComment` asks for the progress lane's actual target path and
pending return **plus** `Effect shapeScan b.variant v (fun _ => False)`. S3
supplies the complete frozen comment path and read-only effect in
`Scan.Comment.body_exit`; `comment_of_target` pairs them and proves the memory
finish. The target comment prefix proof already computes a read effect internally
but its public theorem currently discards it. It must be retained explicitly;
the theorem returning only `Path ∧ Returned` is not asserted to imply it.

[inferred] After merging the progress lane's checked whitespace prefix, that
adapter has **zero proof work** left. Retaining the target comment effect is
estimated at **5–10 lane-minutes**. The other three fields of
`RouteReplay.LiteralRows` are the exact identifier, decimal and quoted
`RouteReplay.Route` callbacks. Their missing early-return facts should be kept
while proving the sibling scalar/progress routes, rather than supplied later
from an already erased `BodyRows` theorem. They remain open here.

### Interface requests

[inferred] For integration, choose either exact replacement:

```lean
scanMemory := S4Shape.V2.scan_memory memoryRows
-- or, sharing per-instance routes:
scanMemory := S4Shape.V2.ScanMemory.RouteReplay.memory_of_routes memoryRouteRows
-- or, using the target-only whitespace/comment adapters:
scanMemory := S4Shape.V2.ScanMemory.RouteReplay.memory_of_literal_routes literalRows
```

[observed] Neither is parameter-free until its explicit rows close. All changes
remain under the scan-memory family; the canonical `SemanticRows` assembly is
not edited by this lane.

[inferred] Shared requests:

- Consolidate `ReturnBarrier`/`ReturnCuts` with the callee and scalar lanes'
  endpoint APIs. The generic theorem supplies nonempty-caller endpoint uniqueness
  and pending-return call-cut bounds without an extra entry/frame assumption.
- Preserve memory facts when the progress/value token-route proofs choose an
  early returned endpoint. Their successful back-edge `Sync` already supplies
  them. A common route result retaining scalar return-site agreement and
  `RouteReplay.Finished` would avoid three separate whole-body simulations.
- Alternatively retain all eleven cross-program formal-read equalities in
  the value replay's returned result, rather than only the six mutable reads.
  The five extra equalities imply `VariantReadonly` using the already proved
  frozen readonly effect and `EntryPair.formals`: reverse the cross-program
  equality, compose frozen exit-to-entry preservation, then the entry equality.
  This must come from the replay itself; using the current value assembly,
  which consumes memory effects, would be circular.
- If using `CallLockstep`, augment the unchanged-template replay relation with
  common typed write traces. Endpoint-only `templateRow.Refines` does not imply
  equal traces. The closed emit trace/call lemmas need no strengthening of
  `EmitRefines`.

### Decisions and current boundary

[inferred] Choices beyond the brief: use an actual-continuation order to settle
returned-prefix uniqueness; track only active/nested frames for cell protection;
extract exact emit logs from the existing symbolic model; offer a call-skeleton
split and a route-sharing assembly alongside the reduced direct `Rows` API.
These are reusable proof lemmas, not a new optimizer checker, process gate,
tracker, compiler option, or semantic entry assumption.

[observed] The full `SemanticRows.scanMemory` is still open. No new admission,
axiom, native proof evaluator, whole-function normalization, held-out input,
remote operation, subagent, cache deletion, staging or commit was used. Runtime
diagnostics and build logs stay under ignored `validator-s4shape/raw/`.

### File inventory and proof stop

[observed] Fifteen Lean modules created under `S4Shape/V2/ScanMemory/`:
`CallLockstep`, `CallTrace`, `CellOperations`, `ControlOrder`, `ControlSteps`,
`EmitTrace`, `FrozenReturn`, `LiteralRoutes`, `Readonly`, `ReturnBarrier`,
`ReturnCuts`, `RouteReplay`, `ScopedCells`, `ScopedFrames`, `SilentSteps`.
Modified: `ScanMemory.lean`, `ScanMemory/Assembly.lean`,
`ScanMemory/Axioms.lean`, and this note. No other tracked path changed.

[observed] Proof source was stable and the final targeted component audit build
passed at **2026-10-26 05:25:56 UTC** (date reading). Proof work stopped then;
the final default S4 package build began at **05:26:22 UTC**, PID 60725.
This stops before the two-hour maximum; no two-hour milestone is claimed.

[observed] Independent inventory at **05:26:50 UTC**: 15 created / 4 modified
paths, all in the family; 18 changed/new Lean sources / 1,776 lines, largest
209 lines. Source caps, whitespace, forbidden proof-construct scan and protected
path diff all pass. This supplements the repository gate, which sees only
tracked files because staging is forbidden.

### Literal-round one-hour checkpoint

[observed] Recorded with `date -u` at **2026-10-26 05:30:28 UTC**. Closed:
frozen returned-endpoint identification; generic returned-segment/value
uniqueness and scoped call-cut bounds; V2 frame restoration, freshness and old
external cells; complete emit store and call traces; non-store stuttering;
direct/call/route assemblies and readonly-formal decomposition; natural-return
memory; target-only whitespace/comment memory adapters. All targeted modules
and the component audit build pass. The cross-lane whitespace callback type
check passes. `npm run check` passes: seven budget categories, 22/22 regressions,
valid issues, 127 LLP docs / 2,970 refs / 4,878 tracked files, zero errors or
unchecked refs, 6.98 s.

[observed] Open: actual scan call alignment, template trace matching and five
readonly reads, or equivalently the strengthened identifier/decimal/quoted
route replays plus the target comment read effect. The row remains conditional.
No new proof goal was started after the 05:25:56 proof stop. The final default
S4 build is running; S3/default, final direct audit and final inventory still
follow. No proof failure or memory-cap event has been observed in that build.

[inferred] Revised proof estimate remains **65–175 lane-minutes**, using shared
route work, versus sixty minutes left to the brief's strict two-hour proof stop.
The inspected sibling interfaces expose these routes as named residuals. End
this bounded attempt with the reusable proved layers and exact integration
interfaces; finish verification and reporting instead of introducing a separate
whole-program effect checker or duplicating the other token-route lanes.

### Literal-round verification ledger

[observed] All Lean commands run from `validator-s4shape/`, sequentially with
`LEAN_NUM_THREADS=1`. Builds retain the package's `-M 30000`; direct Lean calls
also explicitly pass `-M 30000`. Job counts include cached dependencies.

| Command | Result |
|---|---|
| `lake build S4Shape.V2.ScanMemory.ControlOrder --log-level=error` | PASS, 688 jobs. |
| `lake build S4Shape.V2.ScanMemory.ControlSteps --log-level=error` | PASS, 689 jobs. |
| `lake build S4Shape.V2.ScanMemory.FrozenReturn --log-level=error` | PASS, 2,709 jobs, including return barrier and frozen contract. |
| `lake build S4Shape.V2.ScanMemory.ScopedFrames --log-level=error` | PASS, 691 jobs. |
| `lake build S4Shape.V2.ScanMemory.ScopedCells --log-level=error` | PASS, 697 jobs, including final `CellOperations`. |
| `lake build S4Shape.V2.ScanMemory.EmitTrace --log-level=error` | PASS, 2,721 jobs, including paired arbitrary emit runs. |
| `lake build S4Shape.V2.ScanMemory.ReturnCuts --log-level=error` | PASS, 2,721 jobs. |
| `lake build S4Shape.V2.ScanMemory.CallTrace --log-level=error` | PASS, 2,730 jobs, including `SilentSteps`. |
| `lake build S4Shape.V2.ScanMemory.Readonly --log-level=error` | PASS, 2,718 jobs. |
| `lake build S4Shape.V2.ScanMemory.RouteReplay --log-level=error` | PASS, 2,727 jobs. |
| `lake build S4Shape.V2.ScanMemory.LiteralRoutes --log-level=error` | PASS, 2,729 jobs. |
| `lake build S4Shape.V2.ScanMemory.Axioms --log-level=error` | PASS, final targeted source 2,780 jobs, including final `CallLockstep` and all fifteen new modules. |
| Foreground resource wrapper of `lake env lean -M 30000 S4Shape/V2/ScanMemory/Axioms.lean` | Earlier PASS, 46 cones / eight printed axiom reports; final expanded audit recorded below. |
| `lake env python3` read-only overlay runner of `lean -M 30000 raw/ProgressMemoryInterface.lean` | PASS; existing sibling whitespace theorem has exactly `TargetWhitespace`, standard three axioms only. |
| `npm run check` | PASS, 6.98 s; seven budget categories, 22/22 regressions, issues, 127 LLP docs / 2,970 refs / 4,878 tracked files, zero errors/unchecked. |
| Independent Python scope/cap/whitespace/proof-construct inventory | PASS; 15 created / 4 modified paths, 18 Lean sources, 1,776 lines, largest 209. |
| `git diff --check` | PASS; untracked-file whitespace independently covered above. |
| `git diff --exit-code -- validator validator-s4homes showcase/lexer/fragment/ir showcase/lexer/arm-d/image validator-s4shape/S4Shape/V2/Attempt.lean validator-s4shape/lakefile.toml` | PASS; frozen/base/compiler/image and shared canonical assembly unchanged. |

[observed] Development failures were corrected before the successful results
above: reserved Lean identifiers, implicit-name inference, projection reduction,
dependent elimination on arithmetic path lengths, namespace ambiguities and
record-field substitutions. The first cross-lane import probe needed a read-only
module overlay because Lean chooses the first existing package root. An early
diagnostic path was corrected. No check, entry predicate, footprint or expected
provenance hash was weakened. No failed elaboration is counted as a proof pass.

[observed] Final verification completed successfully:

| Command | Final result |
|---|---|
| Default `LEAN_NUM_THREADS=1 lake build --log-level=error` in `validator-s4shape/` | PASS, 4,683 jobs, 2,239.482 s. Includes `S4Shape.V2.Axioms`, all 18 function certificates, 27 encoding blocks, unconditional compilation and runtime provenance checks. Recorded PID 60725; peak child RSS 25,039,536,128 bytes, below 40 GB. No interruption or memory-cap event. |
| Default `LEAN_NUM_THREADS=1 lake build --log-level=error` in unchanged `validator/` | PASS, 4,394 jobs, 1.893 s, including S3's default audit. Recorded PID 90834; cached-build child peak RSS 95,453,184 bytes. |
| Foreground wrapper of `lake env lean -M 30000 S4Shape/V2/ScanMemory/Axioms.lean` | PASS, **54 proof cones**, zero admissions, nine printed axiom reports. All row/endpoint/trace headlines use only `propext`, `Classical.choice`, `Quot.sound`; the surface certificate uses only `propext`. PID 95882, 0.796 s, child peak RSS 1,565,523,968 bytes. |

[observed] Default-build and direct-audit resource/status receipts are in
ignored `raw/final-s4-build.json`, `raw/final-s3-build.json`,
`raw/final-direct-audit.json`. SDK memory monitoring was foreground and exited
when the recorded Lake process exited. The final maximum RSS above is the build
wrapper's child peak, not merely the smaller sampled value. No Lean process
was interrupted, no detached job remains, and no staging or commit occurred.

### Literal-round UTC ledger

[observed] These milestone readings were made with `date -u`; the runner's
completion timestamps and durations are separately recorded above.

| Milestone | UTC |
|---|---|
| Start | 2026-10-26 04:30:06 |
| Combined proof/component audit pass observed | 2026-10-26 05:07:19 |
| Final targeted audit pass observed; proof work stopped | 2026-10-26 05:25:56 |
| One-hour reassessment | 2026-10-26 05:30:28 |
| Full S4 default pass observed | 2026-10-26 06:03:46 |
| Unchanged S3 default pass observed | 2026-10-26 06:05:32 |
| Final 54-cone direct audit | 2026-10-26 06:05:42 |

[observed] The two-hour proof-stop time (06:30:06 UTC) was not reached. The
conditional row is left over precise named hypotheses as authorized by the
brief; the full `scanMemory` field and parameter-free shape refinement are not
claimed. The orchestrator must rerun the repository gate after adding the
fifteen new modules, since this lane is forbidden to stage them.

[observed] Final inventory and protected-path/whitespace checks passed at
**2026-10-26 06:07:44 UTC**, with the same 15 created / 4 modified paths,
18 Lean sources / 1,776 lines, largest 209. The repository gate was repeated
after completing the report: **PASS in 4.89 s**, 22/22 regressions, seven budget
categories, valid issues, 127 docs / 2,970 refs / 4,878 tracked files, zero
errors or unchecked refs (observed with `date -u` at 06:09:14 UTC).

[observed] **Literal-round end / handoff (`date -u`): 2026-10-26 06:09:28 UTC.**
No staging or commit. All requested verification commands have completed.
