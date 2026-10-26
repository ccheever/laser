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
