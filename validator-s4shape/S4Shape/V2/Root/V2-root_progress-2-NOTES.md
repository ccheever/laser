# V2 root progress, round 2

[observed] **The parameter-free root progress row is still open.** This round
does not prove `EmitRefines → ScanRefines → RootCompletes` without additional
hypotheses. It proves a finite replay assembly over smaller local rows and
closes several of their mechanical and scalar components. No admission,
additional axiom, frozen-program edit, shared assembly edit, staging or commit
is included.

## What is closed

[observed] `ProgressAssembly.lean` proves:

```lean
replay_rows_of_certified :
  (EmitRefines → ScanRefines → CertifiedReplay) → Rows
```

[observed] `CertifiedReplay` shares the existing `AtRootEntries` hypotheses
and `Started d`; for each actual `frozen : FrozenRun af c` it produces
`Nonempty (ReplayResult af av frozen.result d)`. `ReplayResult` extends the
actual `VariantRun` with equal returned outcomes, initialized public bytes,
`AccessSafe` for its fuel and `ImmutablePreserved` for its actual final memory.
It requires no equality of byte values, private locals, access logs or fuel.

[observed] Thus all three old fields follow from one richer replay witness:

- Execution projects its actual variant run.
- Protection applies to **any** returned `VariantRun`, including one with
  different fuel. `completed_results_eq` identifies the final results;
  `access_safe_of_completed` transfers safety to shorter fuel and to arbitrary
  fuel beyond the actual halt. Immutability transfers along result equality.
- Output extracts the exact three-u64 bundle and its checked bounds from
  S3's observation. `initialized_output_eq` transfers only the selected public
  initialization bits. `output_ready_of_replay` supplies the original
  `OutputReady`, without a second resource/termination contract.

[observed] These are conditional eliminations of the old protection/output
obligations, **not independent proofs of their original fields for shapeRoot**.
The richer concrete replay remains unconstructed.

[observed] `ProgressChunks.lean` proves finite replay by strong induction on
the actual frozen fuel. A `ReplayChunk av c d t u` contains a positive frozen
`Steps lexerS3 count c t` and an independently sized protected variant prefix
from `d` to `u`. The completed frozen run proves the chosen prefix is shorter
than its remaining fuel. This permits both deleted-assignment stuttering and
whole-helper substitution; no whole-function normalization is used.

[observed] The following smaller components are also closed:

- `call_segment_prefix` lifts an actual prepared helper call, returned local
  segment and actual result assignment into a protected variant prefix. The
  callee's pending body is replaced by an empty local continuation before
  applying `Segment`; the body is not duplicated below a continuation.
- `replay_return_step` executes a real root return from scalar endpoint data,
  carrying its safety and immutable memory.
- `variant_root_callers_empty` derives the empty caller stack from the
  existing `FrameReady` call-rank clause. There is no second interface defect.
- `initial_root_constants` proves the initial scalar substitution relation for
  the constant environment used by the first actual cleanup pass. Its proof
  uses initialized formals and unassigned nonformals, not optimizer evaluation.
- `PureReplay.subst_eval`, `subst_evalList`, and `subst_evalBool` prove successful
  evaluation preservation for the actual `Rewrite.subst`, including its
  short-circuit Boolean simplifications and lane-expression constructor.
- `eval_congr_reads`, `env_valid_invalidate`, `env_valid_assign` and
  `forward_assign_env_valid` prove dependency and alias-environment facts for
  `forwardIR` assignments before dead-local removal.
- Protected one-step prefixes for substituted assignments, guards, facts,
  invariants and branches are proved in `ProgressPure.lean`.

[observed] These proofs do not establish the retained-local/control relation
through `compact`, `purePrep`, `gateChecks`, `collapse`, or their composition
across both cleanup passes. The scalar lemmas' descriptor-length soundness
premise is explicit; it is not inferred for arbitrary unused frame buffers.

## Exact residual rows

[observed] `ProgressLocal.lean` proves:

```lean
replay_rows_of_local_rows (R) (rows : LocalRows R) : Rows
root_progress_of_local_rows (R) (rows : LocalRows R) :
  EmitRefines → ScanRefines → RootCompletes
```

[observed] `R : EntryInput → EntryInput → Config → Config → Prop` is an explicit
parameter. **This lane has not selected and verified a concrete two-pass root
control relation.** Selecting it is part of the remaining work, not a hidden
closed result. With `R' := R af av`, the remaining statements are exactly:

```lean
-- LocalRows.initial
AtRootEntries fun af av c d _ => Started d → R af av c d

-- LocalRows.internal, after EmitRefines and ScanRefines
∀ af av c d, R af av c d → ¬ CallHead c →
  (∃ first, step lexerS3 c = .next first) →
  ∃ t u, Nonempty (ReplayChunk av c d t u) ∧ R af av t u

-- LocalRows.helpers, after EmitRefines and ScanRefines
∀ af av c d, R af av c d → CallHead c →
  (∃ first, step lexerS3 c = .next first) →
  ∃ t u, Nonempty (ReplayChunk av c d t u) ∧ R af av t u

-- LocalRows.returnData, after EmitRefines and ScanRefines
∀ af av c d t values, R af av c d →
  step lexerS3 c = .halt (.returned values) t →
  ∃ expressions rest,
    d.todo = .stmt (.ret expressions) :: rest ∧
    evalList d.frame d.state expressions = .ok values ∧
    values.length = d.frame.results.length ∧
    (d.frame.results.zip values).all (fun (ty,v) => ty.accepts v) = true ∧
    d.callers = [] ∧ PublicInitialized af t d
```

[observed] `CallHead` means the frozen pending task is an actual `.call`.
`PublicInitialized af t d` is equality of initialized bits on `Public af`,
not memory-value equality. Helper rows still owe frozen call-site admission,
paired preparation/aliases/formals, actual result assignment and preservation
of the chosen relation. The root's helpers are `trimmed_end`, `at`,
`declaration`, `emit`, and `scan_line`; the source sites are in frozen
`ir/F0017P0000.lean` and `ir/F0017Z.lean`.

| Residual | Remaining estimate |
|---|---:|
| Select the concrete control/local relation and prove `initial` | 30–60 min |
| `internal`: both cleanup passes, dead locals, collapsed preparation, memory/loop steps | 120–240 min |
| `helpers`: S3 call admission and emit/scan substitution at actual call sites | 60–120 min |
| `returnData`: terminal control and returned scalar/initialization alignment | 15–30 min |
| Separate old protection/output rows after certified replay | 0 min |

[inferred] Revised total: **225–450 lane-minutes**. The previous round's
120–255-minute combined estimate omitted the concrete control/data relation
needed for the optimizer's complete sequence of passes. The new macro replay
and scalar leaves are reusable, but this estimate does not count them as a
completed whole-root simulation.

## Exact Attempt.lean change

[observed] No parameter-free replacement is available. Once a concrete
`replayRelated` and `replayRows : RootProgress.LocalRows replayRelated` are
proved or explicitly retained as residual parameters, the exact change is:

```lean
import S4Shape.V2.Root.ProgressLocal

-- In the SemanticRows record:
rootProgress := RootProgress.root_progress_of_local_rows replayRelated replayRows
```

[observed] Alternatively, a producer of the richer single witness can use:

```lean
rootProgress := RootProgress.root_progress_of_certified_replay replay
-- replay : EmitRefines → ScanRefines → RootProgress.CertifiedReplay
```

[observed] Both expressions have the exact shared field type. The new audit
type-checks the first and the reconstruction of all original `Rows` fields.
Neither expression is presented as discharging the public target without its
remaining explicit hypothesis. `Attempt.lean` is unchanged.

## Interface requests and decisions

[observed] No shared interface change is requested. The previous repair is
sufficient. `RootCompletes = StartedRootCompletes` still holds by `rfl`, and
root callers are already constrained by `FrameReady`.

[inferred] Lane decisions beyond the brief: retain the old three-field Rows
as a compatible interface; introduce one richer replay witness and both
one-step and macro-prefix assemblies; require only initialized public output
bits at the endpoint; preserve successful pure evaluation without requiring
equal errors; expose relation selection plus the four local subrows instead
of claiming a concrete replay. No decision is attributed to ccheever.

## Files

[observed] Only `S4Shape/V2/Root/` changed. `Progress.lean` has a comment-only
repair describing the already-repaired shared interface. New Lean files:
`ProgressOutput.lean`, `ProgressFuel.lean`, `ProgressReplay.lean`,
`ProgressAssembly.lean`, `ProgressCalls.lean`, `ProgressChunks.lean`,
`ProgressFrame.lean`, `ProgressSubst.lean`, `ProgressReads.lean`,
`ProgressPure.lean`, `ProgressLocal.lean`, `ProgressReplayAudit.lean`.
This note is new. No shared, S3, frozen IR, image, compiler or gate file changed.

## Verification and timestamps

[observed] Start (`date -u`): **2026-10-26 01:55:30 UTC**.
New local replay assembly built before **02:17:12 UTC**. The expanded audit
build completed by **02:30:17 UTC**; direct 57-cone audit passed before
**02:30:46 UTC**. Proof work stopped **02:31:36 UTC**, after the conditional
assembly and scalar leaves, with the open rows and revised estimate above.
The one-hour checkpoint and two-hour stop were not reached.

[observed] All Lean verification uses `LEAN_NUM_THREADS=1` and the package's
30,000 MB heap cap; direct audit also uses `-M 30000`. An early direct audit
was mistakenly started while the targeted audit build was still finishing;
it exited in 0.52 s on the pending StaticLayout object. It was rerun only
after that build completed. Remaining verification runs sequentially. No
detached execution, subagent, held-out input, staging, commit or remote command
was used.

[observed] A read-only libproc sample of all visible Lean/lake processes found
the largest visible Lean RSS at **11.660 GiB**. This is a point sample on a
shared machine, not a lane peak measurement. No process exceeded 40 GB in
that sample, and none was killed. Only two short literal-string facts use
`decide +kernel`; no whole-function decide or native_decide is used.

| Command (Lean commands in validator-s4shape unless marked) | Result |
|---|---|
| `lake build S4Shape.V2.Root.ProgressOutput --log-level=error` | Pass; 3,918 jobs after dependent-bitvector and Bool/List API fixes |
| `lake build S4Shape.V2.Root.ProgressReplay --log-level=error` | Pass; 3,919 jobs |
| `lake build S4Shape.V2.Root.ProgressCalls --log-level=error` | Pass; 3,920 jobs |
| `lake build S4Shape.V2.Root.ProgressFuel --log-level=error` | Initial development run failed on tactic indentation; final module rebuilt successfully by ProgressAssembly |
| `lake build S4Shape.V2.Root.ProgressAssembly --log-level=error` | Pass; 3,921 jobs |
| `lake build S4Shape.V2.Root.ProgressFrame --log-level=error` | Pass; final expanded module 674 jobs |
| `lake build S4Shape.V2.Root.ProgressSubst --log-level=error` | Pass; 555 jobs |
| `lake build S4Shape.V2.Root.ProgressChunks --log-level=error` | Pass; 3,923 jobs |
| `lake build S4Shape.V2.Root.ProgressPure --log-level=error` | Pass; 3,922 jobs |
| `lake build S4Shape.V2.Root.ProgressReads --log-level=error` | Pass; 556 jobs |
| `lake build S4Shape.V2.Root.ProgressLocal --log-level=error` | Pass; final 3,930 jobs |
| `lake build S4Shape.V2.Root.ProgressReplayAudit --log-level=error` | Pass; 4,375 jobs, including repaired entry/shared assembly |
| `lake env lean -M 30000 S4Shape/V2/Root/ProgressReplayAudit.lean` | Final pass: 57 checked cones, zero admissions; printed headline sets exactly propext, Classical.choice, Quot.sound; premature attempt failed as recorded above |
| Default `lake build --log-level=error` | Pass; 4,452 jobs, canonical V2 package audit |
| Default `lake build --log-level=error` in unchanged validator | Pass; 4,394 jobs, S3 audit unchanged |
| `npm run check` | Pass, 4.84 s: 7 budget categories, 22/22 regressions, issues, 127 LLP docs / 2,754 refs / 4,654 files, zero errors/unchecked |
| `git diff --check` | Pass, including final verification |
| `git diff --exit-code -- validator showcase/lexer/fragment/ir validator-s4homes validator-s4shape/S4Shape/V2/{Local,RootSplit,Attempt,Composition}.lean` | Pass; protected/shared files unchanged |
| Inline Python source-cap, trailing-whitespace and final-newline check | Pass; 16 root-progress Lean files plus this note, largest source 163 lines |
| Inline read-only libproc sample | Pass; sampled RSS values above |

[observed] Development failures before the final successful builds were type
elaboration/API/scope failures: Boolean/list congruence, dependent bitvectors,
section variable inclusion, explicit recursive rewrite equations, the absent
by_contra tactic, qualified names, and kernel evaluation of literal strings.
An attempted simp expansion of fn_935's parameter projection reached the
recursion-depth limit; it was replaced with the precise two-name projection.
No failed attempt is counted as a passing theorem.

[observed] New files remain untracked under the lane's no-staging instruction.
The repository gate inspects tracked files; the orchestrator must rerun it
after adding these files. The Lean builds and direct audit include the new
untracked sources.

[observed] Final verification (`date -u`): **2026-10-26 02:33:09 UTC**.
The one-hour checkpoint and two-hour stop were not reached during this lane.
[observed] Lane end (`date -u`): **2026-10-26 02:33:43 UTC**. No staging or commit.

## Literal round

[inferred] Lane `sc-s4vrp`, Codex, 2026-10-26. This round follows the
orchestrator's decision 10 in the lane brief: replay the particular literal
functions against the frozen lexer. This attribution is to the orchestrator,
not a new confirmation from ccheever.

[observed] **`SemanticRows.rootProgress` remains conditional.** The new
`Literal.root_progress_of_body` assembles it from six explicit body-region
rows. Initialization, final scalar return, outer-header administration and
EOF suppression after a refusal are proved over the actual quoted root.
There is no parameter-free replacement for the public field yet.

[observed] New closed results:

- `initial_scalars` executes both actual scalar initialization subtrees from
  every admissible `Started` entry. Its witness retains the real task list,
  live frame, initialized locals, unchanged bytes and protected finite path.
- `literal_level_lookup`, `literal_stores_prefix` and
  `finish_initialization` execute the two actual Level[0] stores, the consumed
  assignment and the administrative steps to the first literal loop head.
- `FrozenInit.source_initialized` strengthens S3's existing initialization
  path with its exact two-store byte model, reusing S3's scalar/store
  certificates. The frozen definitions are unchanged.
- `initial_stores_replay` pairs those two initialized headers, including all
  retained header reads, descriptors and public bytes/initialization. Private
  memory, local-cell numbers and access logs need not agree.
- `return_replay` executes both actual final scalar regions, including the
  return instruction. The three returned words agree; the variant path is
  safe and preserves immutable memory. Fuel independence identifies any
  returned frozen run with this concrete scalar execution.
- `literal_header_admission` evaluates the literal outer invariants,
  preparation, condition, rank and decrease check. `physical_replay_of_front`
  closes the finished-input route and leaves only the physical front after
  a true outer test.
- `eof_suppressed` executes both EOF conditionals after a refusal. The
  remaining EOF row is restricted to the zero-refusal emission path.
- `line_replayed`, `outer_replayed` and `certified_replay_of_body` compose
  actual frozen and protected variant prefixes. The outer induction uses
  S3's established `n-base` measure and stage invariants. The original
  `ExecutionReplay`, `ReplayProtection` and `ReplayOutputReady` fields all
  follow from the resulting certified replay; their unconditional proofs
  remain open with the six body rows.

[inferred] `StatePair` is now concrete: a live literal root frame, empty caller
stack, equality of the six used descriptors, equality of a named live-read
set at each boundary, and `PublicEqual`. Source stage invariants and the exact
literal pending tasks are retained in each region predicate. There is no
unselected relation parameter. `ReplayContext` also retains the selected pool
descriptor compatibility derived from the original `EntryPair` and
`PoolsReady`; `SameCaller` alone does not constrain pool placement.

### Literal residuals and assembly

[observed] The exact remaining interface is:

```lean
structure RootProgress.Literal.BodyRows : Prop where
  physicalFront : EmitRefines → ScanRefines → ∀ af av,
    ReplayContext af av → PhysicalFrontReplay af av
  snapshot : EmitRefines → ScanRefines → ∀ af av,
    ReplayContext af av → SnapshotReplay af av
  indentationScan : EmitRefines → ScanRefines → ∀ af av,
    ReplayContext af av → IndentationScanReplay af av
  recovery : EmitRefines → ScanRefines → ∀ af av,
    ReplayContext af av → RecoveryReplay af av
  structural : EmitRefines → ScanRefines → ∀ af av,
    ReplayContext af av → StructuralReplay af av
  eofEnabled : EmitRefines → ScanRefines → ∀ af av,
    ReplayContext af av → EofEnabledReplay af av
```

[observed] The alias definitions are exact Lean statements in
`ProgressLiteralRows.lean`, `ProgressLiteralPhysical.lean` and
`ProgressLiteralEof.lean`. Every result below contains an actual frozen
`RootSplit.Path`, an actual `ReplayPrefix shapeProgram`, and the fixed
post-boundary relation; none assumes a completed variant root execution.
The source-side stage witnesses already have S3 proofs, which remain available
for the residual replay proofs.

| Residual | Precise entry and required endpoint | Estimate, lane-minutes |
|---|---|---:|
| `PhysicalFrontReplay af av` | `HeaderInv af h`, `h.s.base < af.n`, actual frozen header `ReadPath` to `c`, same `RootInvariant`, constant reads and pending frozen body; `StatePair af headerNames c d` and pending literal body. Produce paired paths to `PhysicalPair af h`, either `ProgressPair` or the same nonblank `LineReady`/`LinePair`. | 40–90 |
| `SnapshotReplay af av` | `LineReady af c l` and `LinePair af c l d`. Produce `t,s,depth,u`, frozen path `c→t`, `SnapshotReady af t l s depth`, protected variant prefix `d→u`, and `SnapshotPair af t l u`. | 25–50 |
| `IndentationScanReplay af av` | `SnapshotReady af c l s depth` and `SnapshotPair af c l d`. Produce `t,after,count,refusal,badCol,u`, frozen path, `ScannedReady af t l after count depth refusal badCol`, variant prefix, and `ScannedPair af t l u`. | 45–95 |
| `RecoveryReplay af av` | `ScannedReady af c l s count depth refusal badCol`, `refusal ≠ 0`, `ScannedPair af c l d`. Produce paired paths to `ProgressPair af l.header.s.base`. | 30–60 |
| `StructuralReplay af av` | Same scanned entry with `refusal = 0`. Produce paired paths to `ProgressPair af l.header.s.base`. | 20–45 |
| `EofEnabledReplay af av` | `Exited af c`, `ExitedPair af c d`, and `c.frame.read c.state "s@5117.nref" = .ok (u64 0)`. Produce paired paths to `EofReady af t` and `EofPair af t u`. | 25–50 |

[inferred] Remaining total: **185–390 lane-minutes**. These are revised
estimates after concrete initialization/terminal/header proofs; they do not
count a body-region witness as closed. The expensive parts are the nested
copy/read loops, the live scalar relation at their boundaries, and actual
helper preparation/return at the changed emit/scan sites.

[observed] Once those six witnesses exist, the exact shared assembly change is:

```lean
import S4Shape.V2.Root.ProgressLiteralBody

rootProgress := RootProgress.Literal.root_progress_of_body bodyRows
-- bodyRows : RootProgress.Literal.BodyRows
```

[observed] The stronger producer is
`Literal.certified_replay_of_body bodyRows`; the compatible old three-field
interface is `Literal.replay_rows_of_body bodyRows`. No shared assembly was
edited. No additional shared interface change is requested.

### Literal decisions, files and resource observations

[inferred] Decisions beyond the brief: reuse the frozen proof's stage
invariants as the replay boundaries; compare only the live scalar reads needed
at each boundary; retain the two initialization-store models; keep pool
placement compatibility explicit; and preserve the old three-field `Rows`
interface through the certified replay. A source stage path and its replay are
produced together, rather than requiring a row to replay every arbitrarily
long path that happens to end at a later compatible boundary. No decision is
attributed to ccheever.

[observed] All new source is in `S4Shape/V2/Root/`: `LockstepScalar.lean`,
`ProgressFrozenInit.lean`, `ProgressLiteralSyntax.lean`,
`ProgressLiteralInitScalar.lean`, `ProgressLiteralInit.lean`,
`ProgressLiteralInitStores.lean`, `ProgressLiteralInitialized.lean`,
`ProgressLiteralEntryReplay.lean`, `ProgressLiteralReturn.lean`,
`ProgressLiteralHeader.lean`, `ProgressLiteralPhysical.lean`,
`ProgressLiteralEof.lean`, `ProgressLiteralRows.lean`,
`ProgressLiteralAssembly.lean`, `ProgressLiteralBody.lean` and
`ProgressLiteralAudit.lean`. Only this existing notes file is otherwise edited.
`LockstepScalar.lean` names the generic finite scalar-return machinery for
possible consolidation. No general checker over `scanLocals` was built.

[observed] An initial monolithic scalar simplification was replaced by shallow
statement certificates after recursion failures. A broad `contradiction`
tactic over the entry context consumed about 160 seconds twice; replacing it
with direct elimination of the impossible `Except` equality reduced that
module to about one second. Other development failures were parser, namespace,
dependent-bitvector and explicit-input-pair elaboration fixes. Failed builds
are not counted as proofs.

[observed] `ps` was denied. A read-only libproc sample saw a largest visible
Lean RSS of **11.647 GiB** (05:31:55 UTC sample; the earlier sample was 10.066 GiB); this is a point sample on the shared machine, not a
lane peak. Lean commands use `LEAN_NUM_THREADS=1` and the existing 30,000 MB
heap cap. No process was killed and no detached process was launched.

[observed] A scheduling mistake allowed some header inspection/build commands
to overlap the targeted audit's dependency rebuild. Those commands finished
before 05:24 UTC. Remaining verification is sequential. This overlap violated
the lane's one-Lean-process rule; it is recorded rather than treated as a
compliant run.

### Literal UTC ledger

[observed] Start (`date -u`): **2026-10-26 04:30:08 UTC**.
Scalar initialization certificate passed by **04:51:11 UTC**.
First concrete region assembly passed by **05:00:27 UTC**.
Complete initialization replay and EOF suppression passed by **05:16:36 UTC**.
Outer-header/physical-front refinement passed by **05:21:15 UTC**.
EOF suppression and all these assemblies are kernel proofs; final audit and
verification results are recorded below when complete.

[observed] **One-hour checkpoint (`date -u`): 2026-10-26 05:30:27 UTC**.
Closed: complete initialization replay, actual terminal replay, outer-header
admission and exit, refusal EOF suppression, concrete state relation and the
proved conditional region/body assembly. Open: the six `BodyRows` witnesses
listed above, with a revised **185–390 lane-minute** remaining estimate.
The targeted audit is still rebuilding V2 validation/lowering/label dependencies;
no final full-build or zero-admission claim is made at this checkpoint.

### Literal final verification

[observed] The final pool-context check initially exposed a tuple-pattern
mistake: `PoolsReady` groups the byte and initialization facts beneath one
universal quantifier. The pattern was repaired without changing the statement.
The first long audit build also observed a stale import graph while the new
context lemma was being added; it was not counted as a passing audit. The
fresh build and direct audit below check the final source state.

[observed] Verification commands (Lean commands run in `validator-s4shape/`
unless marked; job counts include cached dependencies):

| Command | Result |
|---|---|
| `lake build S4Shape.V2.Root.ProgressLiteralSyntax --log-level=error` | Final pass, 3,932 jobs; initial prep/return shapes corrected before passing. |
| `lake build S4Shape.V2.Root.LockstepScalar --log-level=error` | Initial namespace/elaboration failure; final dependency rebuild passes (including the smaller final import set). |
| `lake build S4Shape.V2.Root.ProgressLiteralReturn --log-level=error` | Final pass, 3,934 jobs; earlier constructor-pattern/reserved-name errors corrected. |
| `lake build S4Shape.V2.Root.ProgressLiteralInitScalar --log-level=error` | Final pass, 3,933 jobs; normalization attempts replaced by shallow certificates as recorded above. |
| `lake build S4Shape.V2.Root.ProgressLiteralInit --log-level=error` | Initial failures/timeouts; final dependency build passes in about 1 s. |
| `lake build S4Shape.V2.Root.ProgressLiteralAssembly --log-level=error` | Pass, 3,938 jobs; final context-aware version also rebuilt by the final audit. |
| `lake build S4Shape.V2.Root.ProgressLiteralInitStores --log-level=error` | Final pass, 3,935 jobs before prefix extension; complete final prefix rebuilt successfully downstream. |
| `lake build S4Shape.V2.Root.ProgressFrozenInit --log-level=error` | Pass, 3,935 jobs, including the strengthened frozen-header witness. |
| `lake build S4Shape.V2.Root.ProgressLiteralInitialized --log-level=error` | Final pass, 3,937 jobs after an explicit frame rewrite in the store-effect bridge. |
| `lake build S4Shape.V2.Root.ProgressLiteralEntryReplay --log-level=error` | Pass, 3,941 jobs. |
| `lake build S4Shape.V2.Root.ProgressLiteralEof --log-level=error` | Initial elaboration failures; final pass through the Body target, including suppression. |
| `lake build S4Shape.V2.Root.ProgressLiteralHeader --log-level=error` | Initial parser/restoration failures; final pass through Physical. |
| `lake build S4Shape.V2.Root.ProgressLiteralPhysical --log-level=error` | Pass, 3,943 jobs. |
| `lake build S4Shape.V2.Root.ProgressLiteralBody --log-level=error` | Pass, 3,944 jobs; final narrower physical-front/context version also rebuilt by the final audit. |
| `lake build S4Shape.V2.Root.ProgressLiteralAudit --log-level=error` | **Final pass, 4,612 jobs**, by 05:59:27 UTC. Earlier stale-import and pool-pattern failures are recorded above. All 16 new modules are in this dependency graph. |
| `lake env lean -M 30000 S4Shape/V2/Root/ProgressLiteralAudit.lean` | **Pass, 57 new checked cones, zero admissions**. All four printed sets are exactly `propext`, `Classical.choice`, `Quot.sound`. |
| Default `lake build --log-level=error` | **Pass, 4,657 jobs**, including canonical V2 package/component audits, by 06:00:53 UTC. |
| Default `lake build --log-level=error` in unchanged `validator/` | **Pass, 4,394 jobs**, observed complete by 06:01:58 UTC. |
| `npm run check` | Pass, 6.85 s: seven budget categories, 22/22 regressions, valid issues, 127 LLP docs / 2,971 refs / 4,879 tracked files, zero errors/unchecked. Final rerun is recorded below. |
| `git diff --check` | Pass. |
| `git diff --exit-code -- validator showcase/lexer/fragment/ir validator-s4homes validator-s4shape/S4Shape/V2/{Local,RootSplit,Attempt,Composition,Program,Literals}.lean` | Pass: protected/shared sources unchanged. |
| Inline Python cap/whitespace/final-newline assertions | Pass for all 16 new Lean files: 1,992 lines total, largest 385; no trailing whitespace or missing final newline. |
| `ps -o pid,rss,etime,command -ax` | Denied by the sandbox; read-only libproc samples succeeded instead. |

[observed] Read-only inspection commands `lake env lean -M 30000
raw/root-progress/{Inspect,Parts,Header}.lean` ultimately passed. Initial
inspection failures were a relative output path and missing fields in a dummy
input used only for printing symbolic output. These ignored probes are not
proof premises or part of the package.

[observed] Proof work ended after the pool-context repair and fresh audit pass,
**2026-10-26 05:59:27 UTC**. The two-hour proof-stop and 2h15 report milestones
were not reached; the lane ends early after verification. The public
`rootProgress` row remains open exactly over the six `BodyRows` fields above.
No remaining body row is counted as closed. No staged file, commit, held-out
input, shared source edit, frozen IR edit or S3 receipt/image change is included.

[observed] The new Lean files remain untracked under the explicit no-staging
instruction. The Lean builds/direct audit include them; the repository gate
only sees tracked files. The orchestrator must rerun that gate after adding
these files.

[observed] Final `npm run check` rerun: **pass, 5.12 s**, 22/22 regressions,
127 LLP docs / 2,971 refs / 4,879 tracked files, zero errors/unchecked. Final
`git diff --check` passes; all 16 new source files also passed independent
cap/whitespace/newline assertions.

[observed] Lane end (`date -u`): **2026-10-26 06:05:00 UTC**. No staging or commit.
