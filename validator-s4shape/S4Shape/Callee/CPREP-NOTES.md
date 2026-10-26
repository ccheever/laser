# sc-s4cprep: prepared calls and call cuts

[observed] Start: `2026-10-26 04:09:48 UTC` (`date -u`). The lane starts at
`df8196a7`. All delivered files are new and live under `S4Shape/Callee/`.
`Sync.lean`, `SyncSteps.lean`, `Memory.lean`, `Replay.lean`, the frozen IR,
shared relations, V2 sources, package targets and S3 sources are unchanged.
No staging or commit was performed.

[inferred] **Partial delivery using the brief's obstruction fallback.** The
original unconditional `CallSites` row is not closed. There are two precise
entry-interface obstructions, including the requested root/cell obstruction.
The scope-local budget is closed. Checked returns, scalar/public alignment,
reachability, storage and caller Effects are assembled from entry-time facts;
the final remaining row contains preparation and finite policies, not a target
caller execution or a call-budget hypothesis.

## Governing context

[observed] Read `CALLEE-NOTES.md`, repository rules/scope, the root LLP,
foundation/current, LLP 0002.003 §§11.5, 11.7, 11.8, SEARCH/LOWERING, and the
current V2 SPLIT/FACTS/S4SHAPE-REPORT. Foundation is empty. Applied `llp-orient`
and `style`; no panel, orchestrator skill, subagent, remote command, held-out
input or measurement run was used. The canonical target remains refinement
of frozen `lexerS3`; no whole shape-refinement claim is made.

## What is proved

[observed] `PrepRoots.lean` transports `FrameReady`, `EntryPair`, `Effect` and
`Sync` through an injective bounded relabeling of private roots for a parent
without inout parameters. Cells, scalar reads and public bytes are retained.
`sync_normalize_private_root` in `PrepObstruction.lean` explicitly normalizes
one private root to its field cell by a transposition. This produces a different
admissible target invocation; it does not identify that invocation with the
actual original caller or silently change `PreparedPair`.

[observed] `PrepScanObstruction.lean` proves
`frozen_root_state_coincides` directly from the original `RootPre`/raw entry
and unchanged frame. `root_scan_preparation_obstruction` uses S3's
`scan_call_prepared`: relabel a target root to another field cell, retain
parent `Sync`, and **both calls still prepare successfully**, while the
original scan `PreparedPair` becomes impossible. Its premises are the
existing local live/source/token/bundle/argument facts at the actual pending
scan site, not a failed preparation or malformed-target premise.
`PrepRootSites.no_root_callSites_of_scan_mismatch` rules out every alternative
index in the existing `Lite.rootCallees` family at that cut.

[observed] `PrepCallerBounds.lean` proves a second, independent transport:
append a target-only binding at a future cell to suspended target caller
frames. The original parent `EntryPair` and `Sync` still hold.
`PrepCallerTransport.prepareCall_padCallers` proves actual preparation is
preserved, including all checks and allocation. Its
`at_preparation_caller_bound_obstruction` specializes to the real six-local
`atCallee`: if a target suspended caller exists, padding at the current
allocation counter preserves successful `at` preparation but makes the nested
original `PreparedPair` impossible by its `variantPrivateFresh` clause.
These are exact conditional obstruction theorems over actual prepared cuts;
no concrete whole-lexer counterexample or failure of program refinement is
claimed.

[observed] `PrepScope.lean` proves allocation-counter monotonicity and that a
returned activation with an old directly owned cell cannot be recreated by
fresh allocation. `PrepBudget.call_bound_of_localStop` derives
`n + 2 ≤ budget` for any prepared callee's frozen returned segment from the
actual enclosing `LocalStop` suffix and parent `Sync`. Vendor and scan's
activation witnesses are closed (`vendor_oldActivation`,
`scan_oldActivation`); root also has an instance. No confinement or budget
sub-row remains for these scope-local cuts.

[observed] `frozen_return_of_localStop` derives checked source return success
from that same frozen suffix. `PrepReturn.lean` constructs checked target
return success and scalar equality through actual `assignValues`, using
equal result types and the prepared caller-cell map correspondence.
`caller_reads_of_exit` uses the original `ExitPair`'s mapped cells, including
mutated inouts. Public memory/initialization equality survives both returns.

[observed] `PrepEffects.lean` lifts a callee's actual `Effect` to its caller
from footprint inclusion and `ReadonlyPolicy`, an entry-time statement that
each read-only parent formal is outside the callee or forwarded to a read-only
formal, and is not a return destination. `PrepStorage.lean` derives every
storage premise directly from successful preparation and existing parent
`Sync`, reusing S3 argument-alias preservation. `PrepReadonly.lean` closes the
policy for no-inout callees once the finite return-destination exclusion is
given. No ordinary/non-call replay obligation was proved.

[observed] `PrepInput.lean` recovers current `SameCaller`, input contracts and
initialized pools from public equality and a writable-region footprint.
`PrepEntry.preparedPair_of_entries` constructs the actual `PreparedPair` from
the two real `CallSetup`s, the frozen callee's **original** precondition and
the original callee `EntryPair`. It derives caller/input metadata and inherited
constant descriptors/bytes/initialization; these are not extra admission rows.
It does not manufacture the obstructed `EntryPair` or prove every frozen
call-site resource precondition.

[observed] `PrepResume.sync_resume_of_exit` assembles restored control,
scalar/public alignment, frozen reachability and both accumulated parent
Effects. `PrepSites.resumeAligned_of_prepared_policy` proves the full original
`ResumeAligned`, including both checked returns and its budget, from an actual
prepared pair, caller-map correspondence, equal result types, a nonempty
common continuation and the entry-time policies/footprint inclusion.

## Exact assembly and remaining rows

[observed] The main assembly is:

```lean
theorem call_sites_of_family_of_prep_rows
    (q : Program) (caller : Function) (P : EntryInput → Config → Prop)
    (writes : EntryInput → Config → Addr → Prop) (mutable : List Name)
    (old : ∀ i : Invocation q caller caller P,
      OldActivation lexerS3 i.frozen.frame i.frozen.state.nextCell)
    (ι : Type) (family : ι → Row) (allowed : ι → Prop)
    (rows : PreparedSiteRows q caller P writes mutable ι family allowed) :
    CallSites q ⟨caller,caller,P,writes,mutable⟩ (Sync writes mutable) ι family allowed
```

[observed] `PreparedSiteRows` quantifies only a parent invocation/current
`Sync` pair and a frozen `CallHead`. It supplies an allowed family member,
the real `PreparedPair` with unchanged `af,av`, `CallerCellsAligned`, equal
result types, a nonempty common continuation, the two `ReadonlyPolicy`s and
callee-write inclusion in the parent footprint. It has no frozen-suffix,
budget, returned-segment, completed target execution or `ResumeAligned`
premise. The scalar caller-map condition is stronger than merely naming a
cell map: it ties each suspended parent binding by name to its target cell.

[observed] Direct replacements in an assembly, once those entry rows exist:

```lean
vendor_call_sites_of_prep_rows vendorPreparedRows
scan_call_sites_of_prep_rows ι family allowed scanPreparedRows
root_call_sites_of_prep_rows ι family allowed rootPreparedRows
```

[observed] `unchanged_refines_of_prep_rows` consumes those smaller rows plus
the family's refinements and the other lane's unchanged `InternalReplay`.
The root specialization above is the requested local `CallSites`/`Sync`
interface; it does not discharge the separate arbitrary-`R`
`Lite.RootRows.sites : TerminalCallSites ... R` interface. No existing V2
semantic residual parameter has been removed by this lane alone.

[inferred] Residual work and estimates after the shared interface is repaired:

| Named residual | Exact content | Estimate |
|---|---|---:|
| Prepared entry | Real source/target `CallSetup`; source row `.pre i.af baseF`; original `EntryPair`; unchanged `af,av` | 45–90 min for reusable scalar/borrowed construction |
| `CallerCellsAligned` | For each named parent binding pair, `setup.entry.entries.cells.rename b.cell = e.cell` | 20–40 min alongside that construction |
| Frozen admission | Extract each helper's existing S3 resource precondition at reachable vendor/scan/root calls | 45–120 min; vendor first |
| Continuation/results | Equal callee result types; common task tail is nonempty | 10–25 min; finite shape facts |
| Policies/footprint | `ReadonlyPolicy` on both sides and callee-write inclusion; no-inout helper policy already reduced to destination exclusion | 20–45 min |
| Integration | Supply the smaller rows to the closed assemblies and audit | 15–30 min |

[inferred] These overlap; revised aggregate estimate is about 2.5–5 additional
lane-hours after the shared changes, rather than six independent whole-function
proofs. Ordinary replay belongs to sc-s4callee and is not included here.

## Interface requests

[inferred] **1. Separate root identities from scalar-cell ownership in the
shared `CellMap`.** The smallest proposed change is to make its `inouts`
field require only `owns b.cell` and `rename b.cell = e.cell`, and remove
`b.root = cell` from `publicOnly`. Retain `AliasEqual` for root partitions;
if a root-renaming witness is desired, give it its own map without scalar
`values`/cell-coincidence obligations. `FragmentV1Exec.lean` uses roots for
reservation/complete-root checks, and cells for scalar storage. The current
single map forces an extra cross-kind equality absent from both execution
and the parent relation. No stronger public root-entry assumption was added.

[inferred] **2. Bound all suspended target caller cells at paired entry.** Add
the following field to shared `EntryPair` (or an equivalent invariant):

```lean
variantCallerBounds : ∀ caller ∈ d.callers, ∀ b ∈ caller.frame.bindings,
  b.cell < d.state.nextCell
```

[observed] The source counterpart already follows from `cells.callers` and
`cells.bounds`; the target counterpart does not, as the padding transport
proves. [inferred] This field is vacuous at root entry, persists under the
existing monotone `Effect`, and is inherited by actual nested preparation
from current-frame bounds and older-caller bounds. It does not require a
surjective scalar map or equal private caller cardinalities.

[observed] Neither shared change was applied. The negative root-map lemmas
characterize the current shared type and will need retirement or restatement
against that old type when request 1 is implemented. Positive call-cut/return
machinery has been kept independent of those negative root-map modules.
These requests are [inferred] proposals, not human-ratified design decisions.

## Decisions and verification

[inferred] Decisions beyond the brief: use a directly owned old cell as the
activation witness for the scope cut; derive source checked returns from the
actual suffix; express remaining resumption policies entirely at entry; audit
definition cones as well as theorem cones; investigate target-only caller
freshness after proving that the parent relation admits that transport.

[observed] This new worktree initially had no build artifacts. The first
targeted build began rebuilding base dependencies and was interrupted through
its recorded foreground session (exit 130). Existing local build artifacts
were copied with APFS clone copies from `sc-s4sp/validator/.lake/build` and
`sc-s4callee/validator-s4shape/.lake/build` into this worktree. No source or
cache in another worktree was written; no cache was deleted.

[observed] All Lean commands used `LEAN_NUM_THREADS=1`, foreground execution,
and the package's 30,000 MB heap limit. Development checks built each new
module individually; ordinary elaboration failures were fixed before the
audit. One command issued from repository root failed because there is no
root lakefile and was rerun in `validator-s4shape/`. A temporary `/tmp/`
`#check` probe found three unavailable library lemma names. None is a passing
verification claim or a package dependency.

[observed] Final verification ledger (job counts include cached dependencies):

| Command | Result |
|---|---|
| `LEAN_NUM_THREADS=1 lake build S4Shape.Callee.PrepAxioms --log-level=error`, `validator-s4shape/` | Pass, 4,002 jobs; all new modules |
| Foreground Python wrapper of `LEAN_NUM_THREADS=1 lake env lean -M 30000 S4Shape/Callee/PrepAxioms.lean`, same directory | Pass; 16 imported proof modules, 155 theorem cones, 29 definition cones; zero admissions; only `propext`, `Classical.choice`, `Quot.sound` |
| Direct audit resource measurement | Exit 0; final child PID 41462; 7.52 s; child peak RSS 1,652,326,400 bytes / 1.539 GiB. This measures that audit, not all earlier processes. |
| `LEAN_NUM_THREADS=1 lake build --log-level=error`, `validator-s4shape/` | Pass, 4,454 jobs; unchanged default V2 audit |
| Same default command, `validator/` | Pass, 4,394 jobs; unchanged S3 audit/literals |
| `npm run check`, repository root | Pass, 5.24 s; seven cap categories, 22/22 regressions, issues, 127 LLP docs / 2,987 refs / 4,895 files; zero errors/unchecked refs |
| Inline Python new-module inventory | Pass; 17 Lean modules, 1,926 lines, largest 185 lines; newline, whitespace, reference marker and source cap checks |
| `git diff --check`; scoped `git diff --exit-code` | Pass; forbidden/shared/frozen paths unchanged |

[observed] The repository gate inspects tracked files. Staging is forbidden,
so the new modules/report remain untracked; the orchestrator must rerun the
gate after adding them. Their actual Lean cones were independently audited.

[observed] Files created (all under `S4Shape/Callee/`): `PrepRoots.lean`,
`PrepObstruction.lean`, `PrepScanObstruction.lean`, `PrepRootSites.lean`,
`PrepCallerBounds.lean`, `PrepCallerTransport.lean`, `PrepScope.lean`,
`PrepBudget.lean`, `PrepReturn.lean`, `PrepResume.lean`, `PrepEffects.lean`,
`PrepStorage.lean`, `PrepReadonly.lean`, `PrepInput.lean`, `PrepEntry.lean`,
`PrepSites.lean`, `PrepAxioms.lean`, and this `CPREP-NOTES.md`.

[observed] Clock ledger: start `2026-10-26 04:09:48 UTC`; first full new-cone
audit and transition to verification `2026-10-26 04:56:53 UTC`. Import
isolation and final successful build: `2026-10-26 05:00:49 UTC`.
Semantic proof work had already stopped; no ordinary-step obligations were
proved. Final resource audit passed after that build (PID 41462, values in the ledger).

[observed] End (`date -u`): `2026-10-26 05:02:22 UTC`. This run finished before
the one-hour checkpoint; the closed/open assessment and revised estimate above
are its early checkpoint. Neither the one-hour nor two-hour milestone was
reached, so no later milestone timestamp is asserted. Work stopped early on
the proved shared-interface obstructions rather than strengthening an original
entry hypothesis silently. No staging or commit was performed.
