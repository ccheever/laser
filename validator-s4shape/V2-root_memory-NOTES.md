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
