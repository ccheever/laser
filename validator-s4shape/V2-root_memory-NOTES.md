# V2 root_memory lane

[observed] Lane `sc-s4vrm` started at `2026-10-26T01:30:58Z` (`date -u`).
The existing shared row cannot be discharged at a viable paired root entry.
`RootMemory.assembly_rows_inconsistent : StaticRows → SemanticRows → False`
is kernel-checked, with only `propext`, `Classical.choice`, and `Quot.sound`.
This identifies an inconsistent split interface, not a failure of the intended
canonical `Refines lexerS3 shapeImage.toArtifact` theorem.

## Checked obstruction

[observed] `RootSplit.AtRootEntries` and `Local.RootRefines` constrain neither
V2's initial task list nor its equality to the root body. `EntryPair` and
`PoolsReady` also ignore that task list. `RootMemory.pair_variant_todo` constructs
an entry pair after any replacement of V2's tasks.

[observed] `RootMemory.root_memory_entry_obstruction` has precisely these
hypotheses: `RootPre af c`, `EntryPair fn_935 shapeRoot (Public af) c d`,
`SameCaller lexerS3 af av c.state.mem d.state.mem`,
`InputContract shapeProgram av d.state.mem`, and `PoolsReady av d`. Its
conclusion is `¬ RootMemoryAgrees`. It replaces `d.todo` with a return of three
zero counts. This run takes one step, performs no accesses, preserves every
immutable byte, and has a successful empty checked observation. Its scratch
initialization stays false. The actual frozen run initializes `Level[0]`, so
the demanded public initialization equality is false. This works on empty
input as well; it needs no lexical counterexample or held-out input.

[observed] `entry_memory_inconsistent : EntryTransport → RootMemoryAgrees → False`
uses the existing V2 coverage theorem to obtain a valid empty input and the
entry row to obtain a real paired entry. `assembly_rows_inconsistent` applies
the closed emit/ident proofs and the existing scan assembly to obtain the memory
row from `SemanticRows`. No static compilation, entry transport, scan refinement,
or semantic row is fabricated or admitted.

## Closed work and smaller row assembly

[observed] `Frozen.lean` reuses S3's `lex_spans_summary`, `source_completion`,
and execution determinism. It proves the exact frozen `RootReturned` predicate,
its complete `Effect`, and initialization of the first level byte for any
actual returned frozen run. It does not normalize or re-derive the root body.

[observed] `Records.lean` and `Observation.lean` prove that equal public bytes
and equal returned values give equal successful checked observations. The proof
handles both token and refusal branches, distinct caller input records with the
same public addresses, region nonwrap, and capacity bounds. Initialization is
retained in the public equality; each actual run supplies its checked observation.

[observed] `Assembly.lean` proves `agrees_on_of_rows : Rows admit → AgreesOn admit`.
The row family explicitly permits a restricted entry domain. All six subrows
quantify over the same `RootRuns`. Frozen effects are derived, bytes outside
`rootWrites` are transported through both effects and the entry relation, and
the checked observation is derived rather than assumed. Its two instances are:

```lean
root_memory_of_rows : Rows (fun _ => True) → RootMemoryAgrees
prepared_root_memory_of_rows : Rows Prepared → AgreesOn Prepared
```

[observed] `Prepared d` is exactly `d.todo = [.stmt shapeRoot.body]`.
`Prepared.lean` proves the generic `start_tasks` and `entry_start_tasks`, then
`variant_entry_prepared`, from successful canonical entry alone. No additional
caller contract or successful root execution is assumed. `Entry.lean` also
proves the V2 root has no suspended callers from `FrameReady` and the frozen
call-rank bound.

[inferred] After repairing the common root-entry domain, the remaining subrows
and estimates are as follows. Every byte row requires both memory-byte equality
and initialized-bit equality at every address in the displayed range, for every
actual pair of runs at an admitted entry. Each row may consume `EmitRefines` and
`ScanRefines`. Estimates are lane-minutes, not measurements.

| Exact subrow type | Remaining estimate |
|---|---:|
| `ReturnedRow Prepared` | 0 if the repaired `RootValuesAgree` row is supplied through `returned_of_root_values`; otherwise 15–30 |
| `ByteRow Prepared (fun a => TokenRange a 0 (2*a.n+1))` | 30–60 |
| `ByteRow Prepared (fun a => ByteRange a.refusals 0 (12*20))` | 15–30 |
| `ByteRow Prepared (fun a => levelWrites a.scratch)` | 20–45 |
| `ByteRow Prepared (fun a => levelWrites (savedBase a))` | 20–45 |
| `VariantEffectRow Prepared` | 30–60 |

[inferred] The corrected memory attempt is approximately 115–240 lane-minutes
when the return row is reused. The shared interface repair is another 10–20
minutes plus downstream verification. The current unrestricted rows cannot be
instantiated jointly with `EntryTransport`; the obstruction is proved.

## Interface requests

[inferred] The orchestrator should add
`d.todo = [.stmt shapeRoot.body]` as an antecedent in both
`RootSplit.AtRootEntries` and `Local.RootRefines`, then forward it through
`root_function_assembly`. In `Composition.paired_completion`, discharge it with
`RootMemory.variant_entry_prepared a m d startV`. The checked helper makes this
a consequence of existing canonical entry, rather than a stronger public input
contract. Keep the canonical headline and frozen source unchanged.

[inferred] After that shared edit, update the local assembly's entry arguments
and instantiate the six `Rows` fields above. There is no valid replacement for
`SemanticRows.rootMemory` from only emit and scan in the present tree. The
`Obstruction` and `Interface` modules intentionally check the old interface;
remove their imports or update those proofs when the interface is fixed. Add
the retained positive result names to the existing V2 audit when integrating;
no new repository gate is proposed.

## Files and decisions

[observed] Added ten Lean files: `S4Shape/V2/RootMemory.lean` and
`S4Shape/V2/RootMemory/{Frozen,Entry,Zero,Obstruction,Records,Observation,Assembly,Interface,Prepared}.lean`.
Added this note. No tracked source was edited, and no shared interface,
frozen IR, S3 theorem, compiler, literal, or default target was changed.

[inferred] Decisions not dictated by the brief: prove the interface obstruction
instead of silently strengthening a shared predicate; split byte equality by
tokens/refusals/live levels/saved levels; reuse the neighboring value row for
returned-count equality; make the entry-domain restriction explicit in the
local assembly; isolate generic record congruence from concrete region proofs
to avoid expensive definitional reduction. These are lane implementation choices,
not confirmed human design decisions.

## Verification ledger

[observed] All commands below were foreground executions with
`LEAN_NUM_THREADS=1`. Each `lake build` also used `--log-level=error`, except
the initial Frozen build. Counts include cached dependencies.

| Command, from `validator-s4shape/` unless stated | Result |
|---|---|
| `lake build S4Shape.V2.RootMemory.Frozen` | Pass, 2,639 jobs |
| `lake build S4Shape.V2.RootMemory.Zero` | Pass, 2,643 jobs; includes Entry |
| `lake build S4Shape.V2.RootMemory.Records` | Pass, 396 jobs |
| `lake build S4Shape.V2.RootMemory.Obstruction S4Shape.V2.RootMemory.Observation` | Development run: Obstruction passed, 2,645 jobs; Observation failed and was subsequently repaired |
| `lake build S4Shape.V2.RootMemory.Observation` | Pass, 2,641 jobs |
| `lake build S4Shape.V2.RootMemory.Assembly` | Pass, 2,642 jobs |
| `lake build S4Shape.V2.RootMemory.Interface` | Pass, 4,360 jobs |
| `lake build S4Shape.V2.RootMemory.Prepared` | Pass, 2,645 jobs; generic revision 754 ms |
| `lake build S4Shape.V2.RootMemory` | Pass, 4,365 jobs |
| `lake build S4Shape.V2.Axioms` | Pass, 4,446 jobs; existing package audit |
| `lake env lean -M 30000 /private/tmp/sc-s4vrm-rootmemory-audit.lean` | Pass, exit 0; 20 result cones, zero admissions, only the standard three axioms |
| Default `lake build` | Pass, 4,446 jobs |
| Default `lake build --log-level=error` in unchanged `validator/` | Pass, 4,394 jobs; includes S3 admission/literal gate; Axioms rebuilt in 105 s |
| `npm run check`, repository root | Pass, 5.82 s; seven budget categories, 22/22 regressions, issue format, 127 LLP docs / 2,743 refs / 4,640 files, zero errors/unchecked |
| `git diff --check`, repository root | Pass |
| `git diff --exit-code -- validator showcase/lexer/fragment/ir` plus the five shared V2 interface/audit files | Pass; all untouched |
| Python inventory of all ten new Lean files | Pass; largest 102 lines, no tabs/trailing whitespace |

[observed] Development failures are not counted as passing proofs: initial
Frozen predicate/effect projections and entry Boolean projections were corrected;
an overly broad return-step reduction was replaced by `step_return`; the
obstruction was split to avoid normalizing entry validation under substitution;
record congruence was isolated after two concrete-kernel heartbeat timeouts;
an imported `writes` name and a reserved identifier were corrected in Assembly.
One build was invoked from the repository root and failed because there is no
root lakefile. `/usr/bin/time -l` ran the local audit successfully but returned
exit 1 because its `kern.clockrate` sysctl was denied; rerunning through a
foreground Python/resource wrapper passed exit 0.

[observed] `ps` was denied. A read-only libproc/sysctl inspection of this lane's
Lean command observed 10.356 GB RSS before the broad reduction was interrupted
through its foreground session. All new modules use the package's 30,000 MB
heap cap. No process over 40 GB was observed. The successful local audit's
resource wrapper measured 1,771,421,696 bytes maximum child RSS. No clean,
cache deletion, staging, commit, remote command, subagent, timing experiment,
or held-out input was used.

[observed] These additions remain untracked because the lane forbids `git add`.
The repository gate sees tracked files only; the orchestrator must rerun it
after adding them. The independent source inventory and local axiom audit cover
the additions now. No check/script/configuration was added to the repository.

## UTC milestones

[observed] `date -u` at start: `2026-10-26T01:30:58Z`; after the checked
entry obstruction: `2026-10-26T01:46:38Z`; complete root-memory module build
started at `2026-10-26T01:52:53Z`; proof-stop/final-check checkpoint:
`2026-10-26T01:55:39Z`. The one-hour checkpoint (`02:30:58Z`) and two-hour
proof stop (`03:30:58Z`) were not reached; the attempt stopped early on a
kernel-checked inconsistent interface. Final S3/default verification checkpoint:
`2026-10-26T01:58:33Z`. All 11 new files pass the independent whitespace/cap
inventory; the default S3 build passes. The final repository-gate result and
end timestamp are recorded below after that foreground command completes.

[observed] Final `npm run check`: pass, 5.89 s; 22/22 regressions, seven
budget categories, issues, 127 LLP docs / 2,743 refs / 4,641 files, zero errors
or unchecked references. Final `git diff --check`: pass. End (`date -u`):
`2026-10-26T02:00:03Z`. No staging or commit. The requested unrestricted row remains
unproved; the checked obstruction and the smaller prepared-entry assembly are
the handoff.

## Literal round

[observed] Lane `sc-s4vrm`, start (`date -u`): **2026-10-26 04:30:09 UTC**.
The branch starts at the quoted-literal integration, `90970c29`. The repaired
`RootMemoryAgrees` requires `Prepared d`; the legacy obstruction modules still
refer explicitly to the legacy row. This round does not revive that obstruction.

[inferred] The brief gives both a 2h15m proof stop and a later 2h proof stop.
This lane uses the earlier cutoff: **06:30:09 UTC**, with the 2.5h hard deadline
at **07:00:09 UTC**. No staging or commit is authorized.

[observed] Governing context: `CLAUDE.md`, rules and scope fence; LLP 0000;
empty foundation and current LLP 0002.003 §§11.5/11.7/11.8; SEARCH/LOWERING;
SPLIT/FACTS/S4SHAPE-REPORT; V2-QUOTE-NOTES and this family's prior notes.
Applied the local `llp-orient` and `style` skills. Only RootMemory modules and
this note are in scope. The base IR, compiler, quoting definitions and shared
semantic interfaces remain untouched. Decision 10 is [inferred] (orchestrator),
not a confirmed human decision.

### One-hour checkpoint

[observed] `date -u`: **2026-10-26 05:30:00 UTC** (start + 59m51s).
No full `SemanticRows.rootMemory` proof is claimed. Kernel-checked local work:

- `variant_cells : VariantCellFrame`: **all non-byte variant Effect clauses**:
  final frame, fresh cells, old unreachable cells, and both scalar formals.
  The formal proof checks literal statement syntax for no assignment, inout
  borrow or return destination reaching `n@4773` / `tok_cap@4807`; it then
  follows actual interpreter transitions, allocation, forwarding and returns.
- `variant_basic_effects`: returned caller stack, monotone allocation counter,
  and monotone initialized bytes, from the actual safe returned runs.
- `LiteralStores.replay` / `literal_store_chunk_on_run`: **all 19 direct scalar
  store sites** identified on the exact literal roots. Buffer/field/site triples
  coincide by reflexivity. Actual frozen safe steps supply nonwrap. S3's effect
  on the same completed frozen run supplies each direct-store write bound.
  Two current scalar evaluations and control alignment at each site remain.
- `Return.literal_suffix` and `final_boundary_replay`: the exact final subtree
  executes, returns all three counts, and preserves bytes, initialization,
  protected cells and formals. The paired final replay is closed from its
  three shared scalar inputs; no observation or whole-run equality is assumed.
- `InitialAssertions.assertions_exec`, `InitialScalar.counter_exec`,
  `stores_exec`, `consumed_exec`: exact finite initialization certificates.
  The assertion proof uses small checked arithmetic snapshots. These are
  symbolic execution certificates, not yet the paired initialization stage.
- `CallLockstep.chunk`: actual call preparation, callee Segment and resumed
  caller path; consumes the helper's public equality and Effect plus footprint
  inclusion. Internal helper store traces and equal step counts are unnecessary.
- `Stages.root_memory_of_stage_rows`: a concrete, proved seven-subrow assembly
  using S3's existing stage invariants and corresponding literal continuations.
  Its relation is `Stages.Related`, with public bytes/initialized bits, root
  descriptors, live variant frame and stage-specific named scalar reads.
  The final returned stage is closed. The seven fields of `Stages.Rows`
  remain explicit hypotheses: initialization, physical, snapshot,
  indentationScan, refusal, success, eof.

[inferred] Revised remaining estimate at this checkpoint: **110–220 lane-minutes**
for those seven stage rows, with uncertainty concentrated in the outer control
and callee-entry alignment. The remaining session is being spent on paired
initialization. The full row is not expected to fit the available hour.

[observed] All local modules listed above have passing targeted builds. The
largest successful monitored child resource maximum so far is about 2.12 GB;
no 38 GB monitor interruption occurred. An early `ps` attempt was denied.
Foreground builds retain `LEAN_NUM_THREADS=1` and the package's 30,000 MB heap
cap. The final verification ledger and exact remaining types follow below.

### Proof-stop handoff

[observed] Paired initialization closed at **2026-10-26 05:52:26 UTC**
(successful `InitializationStage` build). Proof edits stopped at
**2026-10-26 05:53:57 UTC**, before the chosen two-hour cutoff; subsequent work
is verification and this report. The full root memory row remains **open**.

[observed] `InitializationStage.initialization` proves both actual prefixes
reach the first loop header with the same public memory and initialized bits,
equal root descriptors, equal live scalar inputs, and the literal header
continuation. The two Level[0] stores are identified with S3's existing byte
model on each side. `SourceInitialization.header_with_model` exposes the
frozen model equality by replaying S3's proved initializer; it does not replace
the specification. This removes initialization from the earlier seven-row
handoff. `Stages.final_pair` and `final_boundary_replay` close the final stage.

[observed] Final assembly, kernel checked:

```lean
InitializationStage.root_memory_of_body_rows
  (rows : InitializationStage.BodyRows) :
  EmitRefines → ScanRefines → RootMemoryAgrees
```

The orchestrator's exact `SemanticRows` field replacement, once `bodyRows` is
proved, is:

```lean
rootMemory := RootMemory.InitializationStage.root_memory_of_body_rows bodyRows
```

This lane does **not** supply `bodyRows`; no canonical unconditional refinement
is claimed. No extra axiom, admission, or weakened shared interface was added.

### Six residual statements and estimates

[observed] The exact types are `InitializationStage.BodyRows` in
`RootMemory/InitializationStage.lean`. Each field has the prefix
`EmitRefines → ScanRefines →`; each quantifies `af` and the stage parameter
shown below, then `c d` through `Stages.StageTransition`.

`StageTransition af from allowed branch` means:

```lean
∀ c d, Stages.Aligned af from c d → branch c →
  ∃ t u, Nonempty (ByteLockstep.Chunk (rootWrites af) c d t u) ∧
    ∃ stage, allowed stage ∧ Stages.Aligned af stage t u
```

[observed] `Chunk` contains a positive-length actual frozen prefix and an
independently sized actual literal prefix, proving the variant write footprint.
The endpoint `Aligned` supplies public byte/initialization equality and couples
the existing S3 stage invariant with literal continuations and explicit live
scalar names; it does not assume the desired whole-run observation. Unstated
branches below are `True`.

| Field | From → allowed next stage; branch | Remaining lane-minutes [inferred] |
|---|---|---:|
| `physical` | `header previous` → `header _`, `lineTail _`, or `eof` | 20–40 |
| `snapshot` | `lineTail base` → `afterSnapshot base` | 15–30 |
| `indentationScan` | `afterSnapshot base` → `recovery base` | 25–50 |
| `refusal` | `recovery base` → `header _` or `eof`; frozen `refusal@6753 ≠ .ok (u32 0)` | 20–40 |
| `success` | `recovery base` → `header _` or `eof`; frozen `refusal@6753 = .ok (u32 0)` | 10–20 |
| `eof` | `eof` → `returned` | 10–20 |

[inferred] Total **100–200 additional lane-minutes**, including ordinary call
adaptation but with added uncertainty if helper APIs need a shared extension.
The existing 19 store certificates discharge individual stores once their
address/value evaluations and task positions are aligned; those hypotheses
are not yet discharged at every control point. Public token/refusal/level/
saved byte equality and returned counts remain consequences of the six open
rows, rather than independent finished claims. The entire non-byte variant
footprint is closed by `variant_cells`.

### Interface requests

[observed] `CallCellMap.caller_length_le` proves that an `EntryPair` owning a
suspended frozen caller with distinct cell bindings requires its binding count
to be at most the variant `nextCell`. `root_frame_obstruction` specializes this
to all 375 frozen root locals. `literal_frame_counts` proves the literal root
has 80 locals and literal emit has 12. `first_emit_frame_obstruction` proves
that such a suspended frozen root cannot satisfy the shared emit `EntryPair`
when the variant counter is exactly `80 + 12 = 92`.

[inferred] An early helper call after a fresh literal root entry is likely to
encounter this condition. The theorem explicitly assumes the caller shape,
distinctness and counter; it does not independently prove a complete empty-
input execution reaches that counter. It is an obstruction to this **call
adapter**, not to `RootMemoryAgrees` or canonical `Refines`.

[inferred] Requested shared direction: expose/use direct helper-run theorems
under `CallReady` and actual input/resource relations, without a total
injective map of every suspended caller cell. Emit already has
`EmitRuns.variant_run`; scan may need a corresponding direct adapter. This lane
did not edit shared `EntryPair`, callee modules, or any semantic contract.
`CallLockstep.chunk` can compose such helper paths once supplied.

### Files and local decisions

[observed] Changed `S4Shape/V2/RootMemory.lean` to import the completed work and
this `V2-root_memory-NOTES.md`. Created 27 Lean modules under
`S4Shape/V2/RootMemory/` (2,819 lines total; largest 252):

- Cell/frame effects: `CellLockstep`, `CellProtection`, `ReadOnlyControl`,
  `ReadOnlyCells`, `Cells`.
- Byte/store/call replay: `RunTrace`, `TraceAssembly`, `ByteLockstep`,
  `StoreLockstep`, `LiteralStores`, `FrozenPrefix`, `CallLockstep`, `CallCellMap`.
- Return and concrete assembly: `Return`, `PureSuffix`, `FinalBoundary`,
  `Replay`, `Stages`, `StageAssembly`.
- Paired initialization: `InitialScalar`, `InitialArithmetic`,
  `InitialAssertions`, `InitialLookup`, `InitialExecution`, `InitialEntry`,
  `SourceInitialization`, `InitializationStage`.

[inferred] Local choices beyond the brief: use positive frozen chunks and
independent literal step counts; compare helper public effects rather than
requiring equal internal store traces; prove non-byte effects generically once
and instantiate checked literal statement safety; expose the existing S3
initializer's memory model instead of re-proving its contract; use concrete
S3 stage cuts with explicit live scalar names; retain the stronger trace
assembly as an optional route; report the call-entry cardinality limitation
without weakening a shared predicate. No human ratification is implied.

[observed] Development failures were repaired before handoff: broad assertion
normalization was replaced by small symbolic arithmetic certificates; dependent
Boolean coercion/transparency mismatches were discharged explicitly; record
and state projection mismatches were corrected in the stage initializer and
cardinality proof. Failed development commands are not reported as passes.
The ignored `raw/` directory holds only local generators, audit probes and
foreground resource logs; no process apparatus was added to tracked paths.

### Literal-round verification ledger

[observed] Foreground targeted builds used `LEAN_NUM_THREADS=1` and
`lake build --log-level=error <module>` from `validator-s4shape/`.
Each of the following exact module targets completed successfully (dependencies
include all 27 new files):

- `S4Shape.V2.RootMemory.Cells` — pass, exit 0.
- `S4Shape.V2.RootMemory.FinalBoundary` — pass, exit 0.
- `S4Shape.V2.RootMemory.Replay` — pass, exit 0.
- `S4Shape.V2.RootMemory.InitialScalar` — pass, exit 0.
- `S4Shape.V2.RootMemory.CallLockstep` — pass, exit 0.
- `S4Shape.V2.RootMemory.Stages` — pass, exit 0.
- `S4Shape.V2.RootMemory.StageAssembly` — pass, exit 0.
- `S4Shape.V2.RootMemory.InitialAssertions` — pass, exit 0.
- `S4Shape.V2.RootMemory.InitialLookup` — pass, exit 0.
- `S4Shape.V2.RootMemory.InitialExecution` — pass, exit 0.
- `S4Shape.V2.RootMemory.InitialEntry` — pass, exit 0.
- `S4Shape.V2.RootMemory.CallCellMap` — pass, exit 0.
- `S4Shape.V2.RootMemory.SourceInitialization` — pass, exit 0.
- `S4Shape.V2.RootMemory.InitializationStage` — pass, exit 0.

[observed] The separate `InitialArithmetic` development invocation failed before
repair; its repaired source subsequently compiled as an `InitialAssertions`
dependency. Several failed intermediate proof attempts were corrected; they
are not counted as successful checks. Final family/default builds and the
local all-theorem axiom audit are recorded below when they complete.

### Literal round — capacity-error resumption

[observed] The service-error resumption starts at **2026-10-26 07:13:46 UTC**
(`date -u`), with the previous session's modified and untracked files intact.
The saved `EofPair` target rebuilt successfully (3,014 jobs). No reset, staging,
commit, cleanup, or shared-source edit was performed. The restarted two-hour
proof cutoff is **09:13:46 UTC**; the hard deadline is **09:43:46 UTC**. This
uses the earlier of the brief's conflicting two-hour / 2h15m proof stops.

[observed] Resumption one-hour checkpoint (`date -u`):
**2026-10-26 08:13:47 UTC** (start + 1h1s). The following additional semantic
work is kernel checked:

- `EofStage.replay`: the entire EOF stage, including refusal suppression,
  arbitrary permitted dedents, and the reserved final token. Passed at
  **07:30:23 UTC**; 3,023 jobs.
- `AttributeReplay.replay`: both classification branches, the exact setup,
  and every attribute-clear loop store, with public bytes, initialized bits,
  protected reads and complete source/literal effects. Passed at
  **07:55:20 UTC**; 3,041 jobs.
- `NewlineReplay.replay`: both structural-newline branches, retained arithmetic
  guards, direct emit call, token-prefix validity, source Current and charged
  stack. Passed at **08:03:39 UTC**; 3,046 jobs.
- `SuccessStage.replay`: the complete zero-refusal recovery/success stage,
  including classification, attribute clearing, newline and actual outer
  back edge. Passed at **08:09:52 UTC**; 3,049 jobs.
- `SuccessAssembly.root_memory_of_rows`: a proved assembly over **four**
  named residuals, below. Passed at **08:10:22 UTC**; 3,050 jobs. This does not
  inhabit its `Rows` structure or claim unconditional `RootMemoryAgrees`.

[observed] The internal `Stages.SourceAt .returned` now requires only the
source live frame, empty caller stack, the three exact suffix inputs, exact
return-setup continuation and refusal bound. `Stages.final_pair` still proves
`FinalBoundary` from it. No public semantic contract, entry predicate or
canonical refinement statement changed. This avoids re-establishing resources
that the already-proved pure return suffix does not inspect.

[observed] The current exact integration replacement, once its four fields
are proved, is:

```lean
rootMemory := RootMemory.SuccessAssembly.root_memory_of_rows rows
```

[observed] `SuccessAssembly.Rows` retains the original `StageTransition`
semantics and has these fields, each prefixed by `EmitRefines → ScanRefines →`:

| Field | Exact remaining stage and branch | Lane-minutes [inferred] |
|---|---|---:|
| `physical` | `∀ af previous, StageTransition af (.header previous) PhysicalExit (fun c => read base ≠ read n)` | 20–40 |
| `snapshot` | `∀ af base, StageTransition af (.lineTail base) (fun stage => stage = .afterSnapshot base)` | 15–30 |
| `indentationScan` | `∀ af base, StageTransition af (.afterSnapshot base) (fun stage => stage = .recovery base)` | 25–50 |
| `refusal` | `∀ af base, StageTransition af (.recovery base) HeaderOrExit (fun c => read refusal ≠ .ok (u32 0))` | 20–40 |

[inferred] Revised remaining total: **80–160 lane-minutes**, with helper-entry
and load/store alignment the principal uncertainty. The next bounded work is
refusal recovery's saved-record copy. The completion output of the package `S4Shape.V2.Axioms` build had not yet
been collected when this checkpoint was written. Its successful completion at
08:13:14 UTC (4,723 jobs) is recorded in the final ledger below.


### Literal round — resumed handoff

[observed] The whole `rootMemory` field is **not closed**. The strongest proved
assembly is `SuccessAssembly.root_memory_of_rows`; its four hypotheses are
explicit and uninhabited here. EOF and zero-refusal success no longer appear
among them. The previous literal-round six-row assessment is superseded by
this resumption section. The canonical assembly and shared callee files were
not edited.

[observed] Additional completed refusal components:

- `CopyReplay.replay` pairs the two actual saved-to-live body statements,
  including initialized reads, both stores and increment, with exact models,
  `StatePair`, protected scalar reads and nine-byte slot effects.
- `CopyLoop.replay` pairs the **entire** restoration loop, including every
  invariant, decreasing rank, preparation, final false test and back edge.
  It retains the frozen `Recovery.Ready`, reconstructs the initialized live
  `IndentStack`, preserves all stage reads and proves both root effects.
  The caller must still establish its concrete Ready/Inputs premises and
  position it in refusal recovery. Passed **08:32:51 UTC**, 3,060 jobs.
- `RefusalFields.replay` executes the three actual projected refusal-field
  subtrees grouped as `id ; line ; col`, proves their exact `refusalModel`,
  public memory and initialization equality, complete twelve-byte record
  effects and preservation of stage reads. Its caller must establish the
  concrete field inputs and compose these projections with the original
  refusal continuation. It does **not** prove the full refusal stage.
  Passed **08:36:28 UTC**, 3,063 jobs.

[observed] Exact remaining hypotheses are the fields of
`S4Shape.V2.RootMemory.SuccessAssembly.Rows`:

```lean
physical : EmitRefines → ScanRefines → ∀ af previous,
  Stages.StageTransition af (.header previous) Stages.PhysicalExit
    (fun c => c.frame.read c.state "s@5117.base" ≠ c.frame.read c.state "n@4773")
snapshot : EmitRefines → ScanRefines → ∀ af base,
  Stages.StageTransition af (.lineTail base) (fun stage => stage = .afterSnapshot base)
indentationScan : EmitRefines → ScanRefines → ∀ af base,
  Stages.StageTransition af (.afterSnapshot base) (fun stage => stage = .recovery base)
refusal : EmitRefines → ScanRefines → ∀ af base,
  Stages.StageTransition af (.recovery base) Stages.HeaderOrExit
    (fun c => c.frame.read c.state "refusal@6753" ≠ .ok (u32 0))
```

[observed] `Stages.StageTransition` quantifies over every aligned frozen and
literal configuration and requires an actual positive frozen execution chunk,
an actual literal prefix with `rootWrites` byte effect, and alignment at an
allowed destination. Its definition is in `RootMemory/Stages.lean`; these are
semantic hypotheses, not unchecked transformation claims. When all four are
provided, the exact requested assembly change is:

```lean
rootMemory := RootMemory.SuccessAssembly.root_memory_of_rows rows
```

[inferred] Final remaining work and estimates (lane-minutes, not measured):

| Row | Still needed | Estimate |
|---|---|---:|
| `physical` | Nonempty header branch, physical-line preparation and blank/comment/line-tail destinations; the empty exit is already proved. | 20–40 |
| `snapshot` | Declaration classification and ident call, manual/fallback newline, scalar snapshot setup, live-to-saved copy, refusal initialization and destination alignment. | 30–60 |
| `indentationScan` | Indentation decisions and emit calls, actual scan call/results/bytes, and recovery alignment. | 25–50 |
| `refusal` | Select nonzero branch, install saved count and copy setup, connect `CopyLoop`, restore depth, connect `RefusalFields`, increment, stop-at-20 versus next-header/EOF control and destination alignment. | 15–30 |

[inferred] Total **90–180 lane-minutes**. The snapshot estimate increased after
inspection of `RootSnapshot/Assembly.lean` and `Choice.lean`: this row includes
declaration handling and conditional token emission as well as copying.
The refusal estimate decreased because its two memory-producing components
are now proved. The uncertainty is primarily scalar/control composition and
the direct scan-call interface, not kernel reduction of `scanLocals`.

### Resumption files and decisions

[observed] Only two tracked files differ from the branch baseline:
`S4Shape/V2/RootMemory.lean` imports the proved family modules, and this notes
file records the work. There are **79 untracked family Lean modules**,
**7,470 lines** total, largest **252 lines**. The root import graph reaches
all 79. Forty modules were created in this resumption; 39 saved modules were
retained. `Stages`, `StageAssembly` and `SuppressedEof` were adjusted in the
saved work to expose the sufficient pure-return boundary described above.

[observed] Forty newly created modules, all under `S4Shape/V2/RootMemory/`:

- EOF and paired blocks: `EofCode`, `PairedBlocks`, `EofScalar`, `EofBody`,
  `EofAdmission`, `EofLoop`, `EofLast`, `EofSuccess`, `EofStage`, `BodyAssembly`.
- Success attributes: `AttributeMemory`, `AttributeCode`, `AttributeStep`,
  `AttributeAdmission`, `AttributeLoop`, `AttributeSetup`, `AttributeCondition`,
  `AttributeReplay`.
- Newline and emission: `EmitModelPrefix`, `RootEmitPair`, `NewlineCode`,
  `NewlineYes`, `NewlineReplay`.
- Success assembly: `SuccessAdvance`, `SuccessSelection`, `SuccessStage`,
  `SuccessAssembly`.
- Restoration: `RecordMemoryLockstep`, `RecordByteLockstep`, `CopyModelLockstep`,
  `CopyCode`, `CopySourceCode`, `CopyReplay`, `CopyControl`, `CopyAdmission`,
  `CopyStep`, `CopyLoop`.
- Refusal fields: `RefusalFieldCode`, `RefusalFieldSource`, `RefusalFields`.

[observed] Preserved modules from the interrupted session:

- `ByteLockstep`, `CallCellMap`, `CallLockstep`, `CellLockstep`, `CellProtection`, `Cells`.
- `DirectEmitBundle`, `DirectEmitEffect`, `DirectEmitFrame`, `DirectEmitInputs`, `DirectEmitPrepare`, `DirectEmitReady`.
- `DirectEmitRun`, `EofPair`, `FinalBoundary`, `FrozenEmit`, `FrozenPrefix`, `InitialArithmetic`.
- `InitialAssertions`, `InitialEntry`, `InitialExecution`, `InitialLookup`, `InitialScalar`, `InitializationStage`.
- `LiteralStores`, `PhysicalExit`, `PureSuffix`, `ReadOnlyCells`, `ReadOnlyControl`, `Replay`.
- `Return`, `RunTrace`, `ScalarLockstep`, `SourceInitialization`, `StageAssembly`, `Stages`.
- `StoreLockstep`, `SuppressedEof`, `TraceAssembly`.

[inferred] Resumption choices beyond the brief: retain the sufficient suffix
boundary rather than rebuild unused source resources; use finite quoted
statement certificates and remaining-iteration induction for all new loops;
preserve S3's existing copy invariant instead of deriving a new contract;
transport record access soundness across the identical layouts and entry
geometry; compare memory/initialized bytes and actual-write effects while
allowing different private cells and access-log read entries; stop with the
proved four-row assembly and explicit memory components. The generic pieces
are isolated in the named `PairedBlocks`, `RecordMemoryLockstep` and
`RecordByteLockstep` modules. These are inferred implementation choices,
not human-ratified design decisions.

[observed] Interface requests: no shared change was made. The earlier emit
adapter limitation is bypassed here by `RootEmitPair` using direct helper-run
proofs. A direct scan adapter under `CallReady` and actual input/resource
relations may still be needed for the two scan-using residuals; the earlier
caller-cell-map cardinality obstruction still applies to that stronger adapter
shape. This does not assert an obstruction to the semantic theorem itself.

### Resumption final verification

[observed] Proof implementation stopped after the successful refusal-field
build at **08:36:28 UTC**; verification checkpoint from `date -u` is
**2026-10-26 08:39:49 UTC**. Both precede the restarted **09:13:46 UTC**
two-hour cutoff. The one-hour checkpoint remains **08:13:47 UTC**. No proof
failure or capacity error ended this resumption; the delivered result uses
the brief's explicit smaller-row fallback.

| Command and directory | Result |
|---|---|
| `lake build --log-level=error S4Shape.V2.RootMemory.EofPair` in `validator-s4shape/` | Saved work builds, 3,014 jobs. |
| `lake build --log-level=error S4Shape.V2.Axioms` in `validator-s4shape/` | Pass, 4,723 jobs, completed 08:13:14 UTC. |
| `lake build` in `validator-s4shape/` | Pass, 4,736 jobs, completed 08:38:22 UTC. Canonical V2 audit: 79 result cones, 27 encoding blocks, zero admissions; five explicit semantic families remain in its unchanged statement. |
| `lake env lean raw/RootMemoryAudit.lean` in `validator-s4shape/` | Pass after fixing two missing `Nat` annotations in the local audit script; 1,184 public/private theorem cones, 1,694 declarations, zero admissions or family axioms; only `propext`, `Classical.choice`, `Quot.sound`. It typechecks the four-row assembly. |
| `lake build` in `validator/` | Pass, 4,394 jobs, completed 08:39:29 UTC. S3 exact admission audit 0; 26,632 reachable declarations, 127 owned declarations, 1,501 kernel sources. |
| `npm run check` at repository root | Pass; caps 7 categories, regression tests 22/22, issue format pass, 127 LLP documents and 3,034 references in 4,942 tracked files, zero errors/unchecked. Untracked additions are outside that check until staged by the orchestrator. |
| `git diff --check` | Pass. |
| `git diff --exit-code -- validator validator-s4shape/S4Shape/Callee validator-s4shape/S4Shape/V2/Literals.lean validator-s4shape/S4Shape/V2/Assembly.lean validator-s4shape/S4Shape/V2/Axioms.lean showcase/lexer/fragment/ir` | Pass; protected source paths unchanged. |
| Python inventory over `git ls-files --others --exclude-standard`, line counts, LLP references and import graph | Pass; 79 new Lean files, all below 1,500 lines and reached by the family root import, largest 252. |

[observed] The ignored local resource ledger records every monitored command,
its exit status, UTC interval and sampled RSS. All Lean work ran foreground,
one process at a time, with `LEAN_NUM_THREADS=1`. Largest resumed process RSS
was about **3.26 GiB**; no resource interrupt was required. All source modules
are built in the final default build; intermediate failed development targets
below were repaired and are not claimed as passing invocations. `raw/` probes,
generators and audits are local scratch, not added process apparatus.

[observed] Exhaustive distinct monitored verification commands in this
resumption (repetitions counted, module targets abbreviated below only by
omitting the common `S4Shape.V2.RootMemory.` prefix). All `build` rows use
`lake build --log-level=error` unless the command is written in full:

| Command/target | Successful invocations | Failed development invocations |
|---|---:|---:|
| `lake build` | 2 | 0 |
| `S4Shape.V2.Axioms` | 1 | 0 |
| `AttributeAdmission` | 0 | 1 |
| `AttributeCode` | 1 | 1 |
| `AttributeCondition` | 0 | 1 |
| `AttributeLoop` | 1 | 2 |
| `AttributeMemory` | 1 | 1 |
| `AttributeReplay` | 1 | 5 |
| `AttributeSetup` | 0 | 1 |
| `AttributeStep` | 2 | 2 |
| `BodyAssembly` | 1 | 0 |
| `CopyAdmission` | 1 | 1 |
| `CopyCode` | 1 | 2 |
| `CopyControl` | 0 | 1 |
| `CopyLoop` | 1 | 0 |
| `CopyModelLockstep` | 1 | 1 |
| `CopyReplay` | 1 | 1 |
| `CopySourceCode` | 1 | 0 |
| `CopyStep` | 1 | 0 |
| `EmitModelPrefix` | 0 | 1 |
| `EofAdmission` | 0 | 2 |
| `EofBody` | 0 | 1 |
| `EofCode` | 0 | 2 |
| `EofCode PairedBlocks` | 0 | 1 |
| `EofLast` | 1 | 0 |
| `EofLoop` | 0 | 2 |
| `EofScalar` | 1 | 1 |
| `EofStage` | 1 | 1 |
| `EofSuccess` | 1 | 1 |
| `NewlineCode` | 1 | 0 |
| `NewlineReplay` | 1 | 1 |
| `NewlineYes` | 1 | 1 |
| `PairedBlocks` | 1 | 0 |
| `RecordByteLockstep` | 0 | 2 |
| `RecordMemoryLockstep` | 1 | 1 |
| `RefusalFieldCode RefusalFieldSource` | 1 | 0 |
| `RefusalFields` | 1 | 0 |
| `RootEmitPair` | 0 | 3 |
| `SuccessAdvance` | 0 | 1 |
| `SuccessAssembly` | 1 | 0 |
| `SuccessSelection` | 1 | 2 |
| `SuccessStage` | 1 | 1 |
| `lake env lean -M 30000 raw/RootAttrLiteralProbe.lean` | 1 | 0 |
| `lake env lean -M 30000 raw/RootAttrProbe.lean` | 1 | 0 |
| `lake env lean -M 30000 raw/RootNewlineProbe.lean` | 1 | 0 |
| `lake env lean -M 30000 raw/RootRecoveryLiteralProbe.lean` | 1 | 0 |
| `lake env lean raw/RefusalFieldsLiteralProbe.lean` | 1 | 0 |
| `lake env lean raw/RootMemoryAudit.lean` | 1 | 1 |

[observed] No staging, commit, branch reset, cleanup, frozen-IR edit, held-out
input access, timing run, remote access, or subagent use occurred. The
orchestrator must stage the 79 new files before its final tracked-file checks.

[observed] End checkpoint (`date -u`): **2026-10-26 08:43:24 UTC**.
The final post-report `npm run check` rerun passed in 4.45 seconds with the
same 22/22 regression tests and zero reference errors. The final scope check
passed: exactly the two tracked family files and 79 new family modules;
`git diff --check` passed again. The two-hour and hard-deadline marks had not
yet been reached. No processes are left running by this lane.
