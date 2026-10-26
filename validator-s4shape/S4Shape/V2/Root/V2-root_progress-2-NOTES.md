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
