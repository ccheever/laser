# V2 scan_memory lane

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
