# sc-s4callee: unchanged callers

[observed] Start: `2026-10-26T02:38:30Z` (`date -u`). All changes are new
files under `S4Shape/Callee/`. No shared V2 source, frozen IR, compiler, image,
package target, or index entry has been changed.

[inferred] This is a partial delivery under the brief's explicit fallback.
The general congruence lemma from body equality and callee refinements alone
is **not closed**. Whole `vendor_end`, lite `scan_line` and lite `lex_spans`
remain proved assemblies over named sub-rows. The new emit/ident/at rows do
close for arbitrary surrounding programs with the stated shared interface.

## Context and scope

[observed] Foundation is empty. Governing context is Draft LLP 0002.003
§§11.5, 11.7, 11.8, the current V2 sections of `SPLIT.md`, `FACTS.md`, and
`S4SHAPE-REPORT.md`. Decision 9 was read from local `main` with `git show`;
this lane's LLP copy ends earlier. The specification remains `lexerS3`.
No corpus, timing, image, or deployment claim is made.

## Closed reusable results

[observed] `Local.lean` defines `SameInterface`, `PoolsReady`,
`FunctionRefines`, `AtEntries`, emit/ident/scan rows, and the actual root row
at arbitrary `q`. `functionRefines_v2`, `emitRefines_v2`, `identRefines_v2`,
`scanRefines_v2`, and `rootRefines_v2` are `rfl`. The root keeps the repaired
`d.todo = [.stmt root.body]` premise.

[observed] `Prefix.lean`, `Replay.lean`, `Calls.lean` prove finite safe prefix
composition, actual call/body/return lifting, deterministic prefix cancellation,
and replay with independently sized target chunks. `call_cut_of_refines`
consumes the existing `FunctionRefines`; it constructs the target execution,
safety and immutability. Its `ResumeAligned` hypothesis contains only checked
returns, resumed relation, and `n + 2 ≤ budget`. This last condition prevents
a callee witness from jumping past the enclosing frozen pending return.

[observed] `Assembly.lean` and `Family.lean` assemble local replay into exactly
`FunctionRefines`, including read-only formals, all mapped caller cells and
both existing Effects. The ranked family assembly accepts changed rows as
`FunctionRefines` hypotheses and recursively uses smaller-ranked unchanged
rows; it still requires their local body/call-site sub-rows.

[observed] `Entry.lean`, `Expressions.lean`, `Support.lean`, `Sync.lean` prove
initial equality of every scalar read for an unchanged frame, including
unassigned private locals, supported expression equality, and the scope-local
return assembly. `Sync` keeps an actual frozen reachable prefix, a shared
nonempty task prefix above each entry's own continuation, scalar equality,
public bytes/initialization and the existing Effects. Private cell numbers,
nextCell, access logs and entry continuations need not match.

[observed] `Root.lean` proves `rootRefines_of_terminalRows` and its call-site assembly.
It reuses S3's frozen actual completion and footprint, replays to the pending
return, executes the target return, and derives the checked observation from
public equality and returned values. It introduces no second lexer resource
contract and does not assume a completed target run.

[observed] `Source.lean`, `At.lean` close `at_refines` at arbitrary `q` from
`SameInterface q` and `q.function "at" = .ok fn_944`. `Emit.lean` closes flat
emit from `SameInterface q`. `IdentCalls.lean`, `IdentReadExec.lean`,
`IdentLoop.lean`, `Ident.lean` close range ident from that interface and at
lookup. These reuse the existing symbolic programs, store models, range
invariants/body computations and frozen first-stop equality. Only the
program-dependent execution/safety wrappers were generalized in new modules;
the shared V2 proofs were not edited.

[observed] `Frozen.lean` obtains vendor and scan frozen execution/effect
witnesses directly from S3. `HelperRows.lean` states the remaining helpers at
their exact existing preconditions and obtains frozen witnesses for punct,
number, template, trimmed-end and declaration.

## Exact residual interfaces

[observed] The smallest concrete generic assembly is
`unchanged_refines_of_sync` (in namespace `S4Shape.Callee`):

```lean
FrozenReturns fn P writes mutable →
BodySupported fn →
(∀ i : Invocation q fn fn P,
  InternalReplay lexerS3 q i.av (Sync writes mutable i) (LocalStop i)) →
CallSites q ⟨fn,fn,P,writes,mutable⟩ (Sync writes mutable)
  ι family allowed →
(∀ key, allowed key → (family key).Refines q) →
FunctionRefines q fn fn P writes mutable
```

[observed] `InternalReplay` is a local non-call next-step obligation supplied
with the actual frozen suffix ending at `LocalStop i`. `CallSites` ranges over
a related frozen prefix ending at that same enclosing return and supplies a callee
index, a `PreparedPair` carrying that callee's own precondition and original
entry relation, the same variant `EntryInput`, and `ResumeAligned`. No whole
target execution is hidden in these residuals. See the definitions in
`Replay.lean`, `Calls.lean`, and `Family.lean` for all quantifiers.

[observed] `vendor_refines_v2_of_rows` (also in `S4Shape.Callee`)
consumes `V2.IdentRefines`, local body rows, and call sites for exactly at and
ident. At is closed internally. `vendor_ident_pre` proves the frozen ident
precondition at `start + prefixLen < limit ≤ n` from the existing Source/Live
facts. `vendor_ident_cut_v2` consumes IdentRefines for the actual nested call;
paired preparation/resumed alignment remain explicit.

[observed] `LiteProgram.lean` defines the separately constructed program with
flat emit, range ident, and original scan/root. It proves the shared interface
and all relevant lookups. `Lite.emit_refines`, `Lite.ident_refines`, and
`Lite.at_refines` are closed. `Lite.scan_refines` consumes `Lite.ScanRows`;
`Lite.lex_spans_refines` consumes `Lite.RootRows R` and the scan row. The
root body relation `R` is still an explicit parameter. `Lite.lite_rows` proves
their assembly, not the parameter-free lite floor.

[observed] `Lite.ScanRows` contains vendor ordinary replay/call sites, scan
ordinary replay/call sites, and `OtherScanRows` (punct, number, template).
`Lite.RootRows R` contains initial/internal/return data, terminal call sites, and
`OtherRootRows` (trimmed-end, declaration). Root terminal sites use
`ResumeData`: their source budget bound is derived from the actual halt by
`prefix_bound_of_halt`, not passed as an extra row. Every helper is a precise
`FunctionRefines` statement in `HelperRows.lean`; these are not new axioms.

## Interface requests

[observed] No shared change was applied. `RootCells.lean` proves
`inout_cell_root_coincidence`: the existing EntryPair forces
`b.cell = b.root ↔ e.cell = e.root` for a borrowed field.
`no_entryPair_of_inout_cell_root_mismatch` proves that a mismatch makes such
a prepared entry pair impossible. The reason is the single CellMap.rename
used for both kinds of identifier (`S4Shape/Local.lean`).

[inferred] A parent EntryPair does not supply that coincidence relation for
private record roots. In particular, root calls scan with its private lexical
state. Generic prepared-call construction must handle this through an explicit
root-identity normalization/transport lemma, or a reviewed shared relation
change separating root and cell maps. Adding a stronger public root entry
assumption would not discharge the requested existing row. The obstruction
lemma alone does not refute program refinement or construct a counterexample
to the whole parent row.

[inferred] If shared proof refactoring is desired after integration, the new
program-parametric emit/ident execution wrappers can replace the corresponding
V2 wrappers, with the V2 exports as specializations. That is optional cleanup,
not required to use this lane's modules.

## One-hour checkpoint

[observed] Checkpoint clock read `2026-10-26T03:38:05Z`, 59m35s after start.
Closed: generalized rows and V2 `rfl` instances; finite replay and call cut;
entry scalar/return assembly; arbitrary-q emit, ident, at; frozen vendor/scan;
conditional vendor and lite assemblies; root observation assembly; root/cell
coincidence and obstruction; Effect composition and scalar assignment Effect.
`SyncSteps.lean` is in its final elaboration fix at this checkpoint.

[observed] Open: generic ordinary-step preservation (especially memory and
structured-control invariants), prepared callee-entry construction including
private-root handling, resumed relation/call-cut bounds, five unchanged-helper
instances, whole vendor, and the parameter-free lite scan/root rows.

[inferred] Revised remaining estimate: 3–6 lane-hours. Approximate sub-rows:
ordinary replay 60–120 min; prepared-call/root-identity/return bridge 90–180 min;
frozen call-cut bounds and instantiation 30–60 min. Helper/vendor/lite instances
should reuse that core, rather than become five independent hand proofs.
The lane's hard proof cutoff remains `2026-10-26T04:38:30Z`.

## Decisions beyond the brief

[inferred] Use a concrete Sync relation with a common task prefix over distinct
entry continuations; explicitly retain frozen reachability. Generalize the
existing program-dependent leaf execution wrappers in new modules to close the
lite leaves without waiting for full caller congruence. Reuse the existing root
output/observation lemmas to close root assembly. Keep exact helper preconditions
as named residual rows. Record the root/cell issue without modifying shared
relations or silently strengthening public entry assumptions.

## Verification

[observed] Targeted builds use `LEAN_NUM_THREADS=1`, foreground execution and
the package's 30,000 MB heap limit. Final commands and counts are recorded below. `ps` was
denied by the sandbox. No long normalization attempt, detached process,
subagent, index mutation, commit, cache deletion or held-out access was used.

## Post-checkpoint proof closure

[observed] Proof work stopped at `2026-10-26T03:57:00Z` (`date -u`), before the two-hour cutoff. `SyncSteps.lean` now closes
administrative-state updates and paired scalar assignments, including actual
safe execution, initialized public memory and accumulated Effects. `Memory.lean`
closes public access-byte visibility, typed load value equality, initialized-range
equality, equal public store updates, and read-log Effect preservation. Atomic
memory statement replay and its target address/safety obligations remain open.

[observed] A post-checkpoint interface review corrected an overstrong quantifier:
the initial version asked for whole-call cuts even when a frozen prefix ended
inside the callee, and asked ordinary steps to replay a scope-local return past
its boundary. Final `InternalReplay` and `CallSites` receive a frozen suffix
ending at the enclosing `LocalStop` (same entry frame/callers, pending return).
Root replay instead uses an actual halt. Final assemblies were rebuilt after
this correction; no inconsistent arbitrary-prefix row is part of the handoff.

[observed] The terminal root budget lemma `prefix_bound_of_halt` and
`call_cut_of_refines_to_halt` are closed. The root rows no longer require the
scope-local call-budget sub-row still needed by vendor and scan.

[inferred] The remaining work exceeds this session's proof window. No existing
V2 semantic residual parameter has been removed by this partial delivery. The
orchestrator can import the new arbitrary-program leaf rows and conditional
assemblies; there is no replacement expression claiming to close the whole
shared vendor/scan/root row without the listed hypotheses.

## Files delivered

[observed] Thirty new files; no tracked file changed. All paths below have
prefix `validator-s4shape/S4Shape/Callee/`.

- Generic rows/replay: `Local.lean`, `Prefix.lean`, `Replay.lean`,
  `Assembly.lean`, `Calls.lean`, `Family.lean`, `Root.lean`, `Transport.lean`.
- Concrete relation and operations: `Entry.lean`, `Expressions.lean`,
  `Support.lean`, `Sync.lean`, `Effects.lean`, `SyncSteps.lean`, `Memory.lean`,
  `RootCells.lean`.
- Closed generalized leaves: `Source.lean`, `At.lean`, `Emit.lean`,
  `IdentCalls.lean`, `IdentReadExec.lean`, `IdentLoop.lean`, `Ident.lean`.
- Instances/frozen premises: `Frozen.lean`, `Vendor.lean`, `HelperRows.lean`,
  `LiteProgram.lean`, `Lite.lean`.
- Verification/report: `Axioms.lean`, `CALLEE-NOTES.md`.

## Final verification ledger

[observed] Job counts include cached/replayed dependencies. They are not counts
of newly proved theorems. Commands ran sequentially for Lean; npm and the
read-only source inventory ran independently of the final package build.

| Command and working directory | Result |
|---|---|
| `LEAN_NUM_THREADS=1 lake build S4Shape.Callee.Axioms --log-level=error`, `validator-s4shape/` | Pass, 3,989 jobs; imports all 29 new Lean modules. |
| `LEAN_NUM_THREADS=1 lake env lean -M 30000 S4Shape/Callee/Axioms.lean`, same directory | Pass; 324 new public/private theorem cones, zero admissions; all printed headlines use only propext, Classical.choice, Quot.sound (root/cell lemma uses only propext). |
| Foreground Python `subprocess.Popen` wrapper of that same direct audit, with `resource.getrusage(RUSAGE_CHILDREN)` | Pass, exit 0; PID 68517 recorded at launch, 3.71 s elapsed, child peak RSS 1,656,389,632 bytes / 1.543 GiB. This is the measured final audit, not an asserted peak for every earlier process. |
| `LEAN_NUM_THREADS=1 lake build --log-level=error`, `validator-s4shape/` | Pass, 4,454 jobs; unchanged default V2 package audit. |
| `LEAN_NUM_THREADS=1 lake build --log-level=error`, `validator/` | Pass, 4,394 jobs; frozen S3 default and its zero-admission/literal checks. |
| `npm run check`, repository root | Pass in 5.05 s; seven budget categories, 22/22 caps regressions, issues, 127 LLP docs / 2,827 refs / 4,733 files, zero errors and zero unchecked refs. |
| Inline Python inventory/line-cap/newline/trailing-whitespace check over every new file | Pass; 30 files, 29 Lean modules, 2,751 Lean lines, largest module 170 lines, zero errors. |
| `git diff --check`; `git diff --exit-code`; `git status --short` | Pass; tracked tree unchanged; only untracked `validator-s4shape/S4Shape/Callee/`. |

[observed] The repository gate inspects tracked files. Staging was forbidden,
so it did not inspect these new modules; their full independent inventory and
Lean audit above did. The orchestrator must rerun `npm run check` after adding
these files. The package default target was not changed to import the lane audit.

[observed] Development verification also ran `lake build` for each of these
targets (all with the `S4Shape.Callee.` prefix): `Local`, `Prefix`, `Replay`,
`Assembly`, `Calls`, `Frozen`, `Family`, `Root`, `Source`, `At`, `LiteProgram`,
`Transport`, `Emit`, `IdentCalls`, `IdentLoop`, `Ident`, `Vendor`, `HelperRows`,
`Entry`, `Expressions`, `Sync`, `Lite`, `Effects`, `RootCells`, `SyncSteps`,
`Memory`, and `Axioms`; one invocation built `Frozen Calls` together. `Local`
was initially built without log filtering; later commands used
`--log-level=error`. Their final current versions all pass as dependencies of
the final 3,989-job audit.

[observed] Development failures were ordinary elaboration fixes, not passing
verification: missing qualifiers/imports, a reserved `prefix` identifier,
implicit `writes` resolving to the existing Stmt function, namespace ambiguity,
a missing `ite_true` simplification, explicit input bounds, and type inference
for the audit counter. All were corrected and rebuilt. Small temporary
`lake env lean -M 30000 /tmp/sc-s4callee-{support,memory}-probe.lean` runs
included failed `rfl`/`decide` return-buffer reductions and an unknown BitVec
lemma name. The successful support solution is a small direct-return syntax
certificate, not expression/whole-execution normalization. These probes are
not package dependencies. One build launched from the repo root failed for
lack of a lakefile and was rerun from `validator-s4shape/`.

[observed] `ps -o ...` was denied. `/usr/bin/time -l env LEAN_NUM_THREADS=1
lake env lean -M 30000 S4Shape/Callee/Axioms.lean` checked the audit successfully
but its wrapper exited 1 because `sysctl kern.clockrate` was denied. The Python
resource wrapper above replaced that failed resource-measurement method and
exited 0. No 40-GB process was observed; no process was detached or killed.

[observed] Final verification clock read `2026-10-26T04:00:57Z`. The lane ended
before the two-hour proof cutoff, so there is no fabricated two-hour milestone.
Start, one-hour checkpoint, proof stop and end readings are recorded explicitly.
No staging or commit was performed.

[observed] End (`date -u`): `2026-10-26T04:03:53Z`. The final targeted audit was rebuilt
after the last comment-only source clarification: pass, 3,989 jobs. All 30
new files pass the independent whitespace/newline/source-cap inventory.

## Round 2

[observed] Start: `2026-10-26 04:09:44 UTC` (`date -u`), at `df8196a7`.
Proof work stopped at `2026-10-26 04:59:40 UTC`. The two-hour cutoff from
the lane rules is earlier than the opening brief's 2h15m cutoff; neither
was reached. This round uses one agent and only foreground Lean execution.

[inferred] **Partial delivery under the brief's fallback. InternalReplay is
not closed outright.** Atomic memory and structured-control replay are proved,
including target execution, safety, immutable memory and cumulative Effects.
The remaining obligation is source coverage/provenance and confinement. The
eight instances are assemblies over that named source-only obligation, not
parameter-free InternalReplay results. No CallSites obligation was proved.

### Closed work

[observed] `MemoryAddress.lean` proves scalar and lane address transport from
actual Sync-related states, including initialized-range tests. `FrameRead.lean`
preserves declaration types and rank signs while cell identities differ.
`MemorySafety.lean`, `MemorySteps.lean` and `MemoryAtoms.lean` prove actual scalar
and lane loads/stores, equal loaded payloads, typed local updates, public bytes,
logged access permission, immutable-region preservation and cumulative Effect.
`MemoryChecks.lean` replays explicit access propositions and their initialization
tests; these propositions do not themselves log accesses.

[observed] `ControlEval.lean`, `ControlSteps.lean`, `ControlSupport.lean` and
`ControlNext.lean` cover skip, sequencing, guards/facts/invariants, if preparation
and branches, every loop task, invariant/rank/decrease checks, and nearest active
break/continue markers. `sync_control_of_next` extracts its certificate from the
actual frozen next transition. It retains explicit source conditions that exits
find a marker inside the active prefix and that the resulting todo does not
consume the entry continuation. Return-buffer support of the resulting active
prefix is proved, rather than an additional replay assumption.

[observed] `FrozenPrefixes.lean` derives source transition safety, actual event
permission and every stored byte's write bound from a prefix strictly inside an
existing FrozenRun. `MemoryFromFrozen.lean` uses S3's source inversions to replay
actual scalar load/store transitions without separate assumed addresses, typed
payloads or access permissions. These wrappers still require the prefix bound
and the source head's syntax/support facts.

[observed] `ScopeReturn.lean` proves that executing a pending return strictly
lowers caller depth. A pending return without callers halts, so frozen next-step
prefixes cannot pass it. Consequently `root_localPrefixBound` is closed for the
original RootPre, conditional only on the FrozenRun quantified by that bound
predicate. This does not construct a scope-local root FrozenRun from the terminal
root summary and does not discharge RootBodyRows for the existing terminal R.

[observed] `SupportInstances.lean` evaluates three kinds of certificates for all
eight bodies: the original BodySupported; ordinary expression/descriptor and
protected-formal syntax support; and local-return syntax. The bodies are
`fn_951` punct, `fn_938` number, `fn_947` template, `fn_950` trimmed, `fn_948`
declaration, `fn_949` vendor, `fn_934` scan and `fn_935` root. **No statement form
is missing.** Number and template return computed expressions, so the earlier
direct-return shortcut fails for them; their return buffer dependencies are
instead simplified using the proved expression-dependency equations. The large
scan/root syntax certificates unfold their existing `stmt_934_0`/`stmt_935_0`
subterms separately. No execution evaluator or whole function is normalized.

[observed] The used descriptor names are: none for punct; only `b` for number,
trimmed, declaration and vendor; `b`/`toks` for template and scan; and the five
caller buffers for root. `RegionInstances.lean` and `DescriptorInstances.lean`
close UsedRegions and UsedDescriptors for every one, from its existing entry
predicate. No equality of unrelated pool placements is required. The optional
more general pool-region transport theorem is in `PublicRegions.lean`.

### Exact assembly and remaining source rows

[observed] `OrdinaryStep` in `Ordinary.lean` is a source-only certificate. Its
constructors cover every ordinary statement form and assume no target step,
target safety or target execution. `OrdinaryStep.actual`, `.supported` and
`.replay` are proved. The exported assembly is:

```lean
internal_replay_of_source
  (interface : SameInterface q)
  (regions : UsedRegions i)
  (source : OrdinarySource fn i.af i.frozen (writes i.af i.frozen) mutable) :
  InternalReplay lexerS3 q i.av (Sync writes mutable i) (LocalStop i)
```

[observed] `OrdinarySource` quantifies the actual frozen prefix and suffix ending
at the original LocalStop. For each related non-call next step it must produce
an OrdinaryStep certificate for the current active prefix and show the resulting
prefix remains nonempty. `OrdinarySources` in `OrdinaryRows.lean` quantifies this
over the original Invocation. It is the remaining direct residual for each body.
It includes source syntax provenance, locally confined exits, the source facts
needed by explicit access propositions, and store footprints. The new primitive
lemmas close the semantic replay after these facts are obtained.

[observed] `BoundedSource.lean` splits this further into two precise hypotheses:

1. `BoundedOrdinarySource fn i.af i.frozen (writes i.af i.frozen) mutable`:
   the same source certificate/nonempty conclusion, restricted to prefixes with
   `count < run.count` of a supplied FrozenRun. No target state occurs.
2. `LocalPrefixBound writes mutable i` (`ScopeReturn.lean`): for a reachable
   source c in the original frame/callers, a non-call `c → t` and an actual
   suffix `t → final` ending at LocalStop imply `count < run.count` for the
   supplied FrozenRun. This is closed for root; it remains open for live-caller
   helper invocations. FrozenReturns is an explicit input to this alternate
   assembly, and remains available from round 1 for the five helpers, vendor
   and scan. The terminal root summary has not been converted here to that
   scope-local interface.

[observed] `internal_replay_of_bound_coverage` combines exactly those hypotheses,
FrozenReturns, SameInterface and UsedRegions. `unchanged_refines_of_ordinary`
then combines ordinary replay with the **unchanged existing CallSites** family.
There is no call preparation, callee admission or resumed call-site proof in
this round.

[observed] `InternalInstances.lean` exports `<name>_ordinary_rows` and
`<name>_internal` for all eight names above. Each body-row proof is one
application of `body_rows_of_ordinary`, its evaluated BodySupported and its
closed region instance, leaving only `OrdinarySources` explicit. For example,
the orchestrator can fill the current Lite.ScanRows fields with
`Round2.vendor_internal sourceVendor` and `Round2.scan_internal sourceScan`
**once the corresponding source facts are proved**. No existing semantic
residual field can be removed from the assembly on this delivery alone. The
root result is a scope-local BodyRows instance; it is not a replacement for
the terminal RootBodyRows/internal field with boundary Halted.

[inferred] Revised estimates for closing the common source layer: 90–150 minutes
for bounded syntax/provenance and access-proposition coverage; 45–90 minutes
for live-caller confinement/no stale-frame re-entry and the prefix bound.
The eight evaluations and target replay should then be reused directly, not
reproved per helper. These estimates exclude the separate CallSites lane.

### Interface requests and decisions

[observed] The original BodySupported only constrains buffers in returns
(`Support.lean`). It cannot alone imply the proposed generic theorem.
`Obstructions.lean` proves `skip_internal_obstruction`: for an invocation whose
body is skip and whose entry continuation is a pending return, BodySupported
holds and the actual zero-length suffix satisfies LocalStop, but InternalReplay
is impossible because Sync cannot consume its nonempty active prefix into the
entry continuation. This is a conditional obstruction at such an Invocation,
not a counterexample to refinement of any of the eight actual bodies.

[inferred] The common source theorem needs a stronger syntax/confinement
interface than return-buffer support. The existing broader syntax certificates
are supplied here, but the theorem connecting them to source prefixes is open.
Keep this as a source invariant; do not strengthen public helper preconditions
or weaken Sync to hide it. No shared interface change was applied.

[inferred] Decisions beyond the brief: keep all existing definitions intact;
name source-only certificates and the bounded coverage/confinement split;
restrict region transport to the descriptors actually used by a body; provide
the conditional body instances and an honest obstruction instead of naming a
conditional theorem `internal_replay_of_supported`. The source-only certificate
intentionally excludes call statements; their obligations stay with CallSites.

### Files and verification

[observed] Only this notes file was changed. Twenty-four new Lean modules were
added under `S4Shape/Callee/` (2,188 lines total, largest 181 lines):

- Atomic replay: `MemoryAddress`, `FrameRead`, `MemorySafety`, `MemorySteps`,
  `MemoryAtoms`, `MemoryChecks`, `FrozenPrefixes`, `MemoryFromFrozen`.
- Structured control: `ControlEval`, `ControlSteps`, `ControlSupport`,
  `ControlNext`, `ScopeReturn`.
- Source and assembly: `Ordinary`, `BoundedSource`, `OrdinaryRows`,
  `InternalInstances`, `Obstructions`.
- Certificates/transport: `ReplaySyntax`, `SupportInstances`, `PublicRegions`,
  `RegionInstances`, `DescriptorInstances`.
- Audit: `Round2Axioms`.

[observed] Lean commands ran sequentially with `LEAN_NUM_THREADS=1` and the
package's 30,000 MB heap cap. The final ledger is:

| Command / directory | Result |
|---|---|
| `lake build S4Shape.Callee.Round2Axioms --log-level=error`, `validator-s4shape/` | Pass, 4,013 jobs; imports all round-2 modules and the original audit. |
| `lake env lean -M 30000 S4Shape/Callee/Round2Axioms.lean`, same directory, foreground Python resource wrapper | Pass, exit 0; **696 total Callee theorem cones**, including round 1, zero admissions. Printed headlines use only propext, Classical.choice, Quot.sound. PID 37097 recorded at launch; 1.11 s; child peak RSS 1,654,243,328 bytes (1.541 GiB). This measures the final direct audit, not every development build. |
| `lake build --log-level=error`, `validator-s4shape/` | Pass, 4,454 jobs; default V2 package/audit unchanged. |
| `lake build --log-level=error`, `validator/` | Pass, 4,394 jobs; frozen S3 default, zero-admission and literal audits unchanged. |
| `npm run check`, repository root, initial final-check pass | Pass, 4.89 s; seven budget categories, 22/22 regressions, issue formatting, 127 LLP documents / 2,994 refs / 4,902 files, zero errors and unchecked refs. |
| Foreground inline Python inventory over every new lane file | Pass, 24 files, 2,188 lines, largest 181, zero cap/newline/trailing-whitespace errors. |
| `git diff --check`; protected-path `git diff --exit-code -- validator showcase/lexer/fragment/ir .../Calls.lean .../Family.lean .../RootCells.lean` | Pass; protected sources unchanged. |

[observed] The repository gate sees tracked files. Staging was forbidden, so
it did not inspect the 24 new modules. Their independent inventory and complete
Lean admission audit above do cover them. The orchestrator must rerun the gate
after adding the new files. No default audit target, source IR, compiler, image,
shared V2 module, Calls.lean, Family.lean or RootCells.lean was changed.

[observed] Development verification also ran `lake build` on these targets,
all prefixed `S4Shape.Callee.` and all ultimately passing in the final audit:
`MemoryAddress`, `FrameRead`, `MemorySafety`, `MemorySteps`, `MemoryAtoms`,
`ControlEval`, `ControlSteps`, `Obstructions`, `MemoryChecks`, `SupportInstances`,
`Ordinary`, `OrdinaryRows`, `PublicRegions`, `ControlSupport`, `RegionInstances`,
`FrozenPrefixes`, `ScopeReturn`, `BoundedSource`, `InternalInstances`,
`MemoryFromFrozen`, `DescriptorInstances`, `ControlNext`, `Round2Axioms`.
One early invocation built FrameRead and MemorySafety together; the final
versions were rebuilt individually and by the combined audit.

[observed] Temporary direct probes used `lake env lean -M 30000` on
`/tmp/sc-s4callee-control-probe.lean` (pass, constructor binder inspection),
`/tmp/sc-s4callee-syntax-certificate.lean` (pass, three small certificates), and
`/tmp/sc-s4callee-syntax-probe.lean` (exit 1: an incorrectly qualified print;
its syntax-only executable evaluations returned true and empty return-buffer
lists). The latter also showed why kernel reduction of the existing
well-founded exprBuffers traversal gets stuck. The final certificates use its
proved equations and small syntax evaluation instead.

[observed] Initial development failures were ordinary elaboration fixes:
implicit identifiers colliding with opened names, reserved identifiers,
constructor binder order, monadic/Boolean simplification, record-update layout,
missing list lemma names, and the unsupported direct-return shortcut for
number/template. A root descriptor `simp` attempt hit recursion depth; it was
replaced by projection reduction and small closed decisions. All corrected
modules pass the full audit. No failed command is counted as passing evidence.

[observed] Verification milestone clock readings: `04:30:47 UTC` after all
eight syntax certificates first passed; `04:58:36 UTC` after the complete new
audit build passed; `05:01:01 UTC` after both package defaults and the initial
repository gate passed. All readings are on 2026-10-26 and were taken with
`date -u`. No held-out inputs, timing runs, remote commands, detached processes,
subagents, staging or commits were used.

[observed] The repository gate was rerun after writing Round 2: pass in 4.69 s,
with the same 22/22 regressions and 127 documents / 2,994 references / 4,902
tracked files. The report will be finalized before the one-hour checkpoint
(`05:09:44 UTC`); no one-hour or two-hour result is fabricated for an unreached
milestone.

[observed] Final repository-gate rerun: pass in 5.10 s, with unchanged counts
and zero errors. Final scope inventory confirms exactly 24 new Lean modules
and this notes file as the only tracked change. End (`date -u`):
`2026-10-26 05:03:33 UTC`. One-hour and two-hour checkpoints were not reached.
No staging or commit was performed.

## Round 3: InternalReplay closed

[observed] Start (`date -u`): `2026-10-26 06:14:28 UTC`, at `8e99e8bf`.
All three requested targets are closed. The completed eight-instance assembly
was built and clocked at `2026-10-26 06:49:05 UTC`. Proof construction ended
before the one-hour checkpoint; subsequent work is verification and this report.

### Governing context

[observed] Read Round 2 above; `CLAUDE.md`, `rules/RULES.md`,
`rules/NOT-DOING.md`; LLP 0000 and the empty foundation/current overlay;
LLP 0002.003 §§11.5, 11.7, 11.8; SEARCH/LOWERING; and the current V2
SPLIT/FACTS/S4SHAPE-REPORT. Decision 11 was read with
`git show main:llp/0002.003.001-s4-search-record.research.md` (§3).
The `llp-orient` and `style` skills supplied context and module organization.
Scope is only `S4Shape/Callee/`; the frozen specification and canonical
`Refines lexerS3 shapeImage.toArtifact` boundary are unchanged. No apparatus,
new language decision, corpus access, timing claim, or LLP update is introduced.
Context hand-off: none.

### Closed source and confinement rows

[observed] `boundedOrdinarySource_of_syntax` (`SourceCoverage.lean`) proves the exact
existing `BoundedOrdinarySource` predicate. `ClosedSources.lean` exports
`Round3.<name>_bounded_source` for punct, number, template, trimmed, declaration,
vendor, scan, and root. These are program-parametric in the original Invocation;
there is no source-coverage hypothesis in an instance.

[observed] `SourceSyntax`, `SourceContinuation`, `SourceHead`, and `SourceReach`
prove a source-machine invariant for the original activation and its suspended
continuation. Every active task retains buffer/write provenance in the original
body. Preparation is checked outside its loop and the body inside its marker;
nearest break/continue cannot consume the entry tail. The final task retains a
syntactic guaranteed return, so the active continuation remains nonempty.
Nested calls save that continuation; returns restore it. A fresh call cannot
create the original old frame. The invariant is proved over actual `Steps`,
not assumed as another source row.

[observed] `SourceAuthority` and `SourceAccess` prove that a descriptor forwarded
from an entry buffer supplies the exact region, extent and writable permission
for a successful scalar or lane address check. A read's successful check supplies
its initialized-byte proposition. `SourceAtoms` also proves that every field in
a successful access-proposition map has `ok = true`. This closes the unlogged
`checkAccess` case, rather than trying to obtain its permission from AccessSafe.
Logged store byte bounds still come from the supplied FrozenRun's actual log.

[observed] `localPrefixBound_of_oldActivation` (`LocalBound.lean`) proves the existing
`LocalPrefixBound`, including live callers. It reuses `PrepScope`/`PrepBudget`'s
proved freshness and no-re-entry facts without editing those modules. Once the
original pending return is executed, the old frame is absent forever; neither
a same-frame prefix after that boundary nor a later original LocalStop is
possible. `SourceInstances` supplies directly owned old cells for the five
helpers and reuses the existing vendor/scan/root witnesses. All eight
`Round3.<name>_bound` instances are closed.

[observed] `TailExtension`/`TailSteps` prove that extending the outermost
continuation commutes with every successful source transition, including calls,
returns and loop exits. Nested callee task lists are unchanged; only the outer
saved continuation is extended. State and frame are identical and finite-prefix
safety transports. `root_frozen` (`RootFrozen.lean`) cuts S3's actual terminal root run
at its checked pending return, extends its continuation, and recovers the exact
scope-local FrozenReturns interface, including the existing root effect and
immutability. This closes the root gap recorded in Round 2.

### Exact assembly changes

[observed] `ClosedInternal.lean` exports `Round3.<name>_ordinary_rows` and
`Round3.<name>_internal` for every name above, taking only `SameInterface q`.
The original `Round2.<name>_ordinary_rows` and `Round2.<name>_internal` exports
in `InternalInstances.lean` now specialize these with `Lite.interface` and
have **no OrdinarySources, BoundedOrdinarySource, or LocalPrefixBound premise**.
`Round3Axioms.lean` checks each exact closed InternalReplay type explicitly.

[observed] For V2 assembly use `Round3.vendor_body_v2` directly. The additional
`Round3.vendor_refines_v2_of_callSites` consumes only this existing separate row:

```lean
CallSites V2.shapeProgram vendorRow (Sync (fun _ _ _ => False) [])
  Bool (vendorCallees V2.shapeIdent) (fun _ => True)
```

[observed] It supplies the closed body, ident, and at results itself. For lite
scan use `Round2.vendor_internal` and `Round2.scan_internal` without arguments.
These statements retain `LocalStop i` and the original Sync; the separate
terminal RootBodyRows relation/assembly has not been changed. This round proves
all requested local InternalReplay rows, not the parameter-free whole lite/V2
refinement pending the parallel CallSites integration.

### Interface requests and decisions

[observed] **No EntryPair or CellMap fact is left as a hypothesis.** No shared
relation, Calls, Family, RootCells, or Prep module was edited. CallSites work is
owned by the parallel lane and is not claimed here. No source/provenance/bound
sub-row remains open against this brief.

[inferred] Implementation choices beyond the brief: use a small final-return
syntax certificate instead of a general completeness theorem for hasLocalReturn;
track the original frame's current and suspended tasks rather than impose a
program-wide syntax invariant on arbitrary callers; reuse the existing old-cell
freshness theorem; prove descriptor authority separately from logged safety;
extend the outer continuation to reuse S3's root completion; and generalize
closed exports over the surrounding q so V2's vendor can use the same proof.
No public entry predicate or replay relation was strengthened or weakened.

### Files

[observed] Changed existing files: `InternalInstances.lean`, `Round2Axioms.lean`
(the audit prose/log now reflects closed instances), and `CALLEE-NOTES.md`.
Eighteen new Lean modules, all under `S4Shape/Callee/`:

- Source syntax/continuations: `SourceSyntax`, `SourceContinuation`, `SourceHead`,
  `SourceReach`.
- Authority and atoms: `SourceAuthority`, `SourceAccess`, `SourceAtoms`,
  `SourceCoverage`.
- Bounds and instances: `LocalBound`, `SourceInstances`,
  `SourceDescriptorInstances`, `SourceRegionInstances`, `ClosedSources`.
- Root reuse: `TailExtension`, `TailSteps`, `RootFrozen`.
- Closed assembly/audit: `ClosedInternal`, `Round3Axioms`.

### Verification and milestones

[observed] Milestone clocks (`date -u`, 2026-10-26): `06:25:22 UTC` after
source task tracking built; `06:39:09 UTC` after the first seven closed source
instances built; `06:49:05 UTC` after all eight closed InternalReplay instances
built; `06:50:09 UTC` after the full lane admission-audit target passed.
The one-hour checkpoint is recorded below. The 2h15m checkpoint has not been
reached. The brief's fallback was not used.

[observed] Lean commands run sequentially, foreground, with
`LEAN_NUM_THREADS=1` and a 30,000 MB heap cap. Development targeted builds were
`lake build S4Shape.Callee.<Module> --log-level=error` for LocalBound,
SourceSyntax, SourceContinuation, SourceHead, SourceReach, SourceAuthority,
SourceAccess, SourceInstances, SourceAtoms, SourceCoverage, ClosedSources,
TailExtension, TailSteps, RootFrozen, InternalInstances, and Round3Axioms.
Every final module is imported by the passing lane audit. A temporary
`lake env lean -M 30000 /tmp/sc-s4callee-round3-probe.lean` printed constructor
binder order successfully; the access-probe file was only written, not executed.

[observed] Development failures were ordinary elaboration corrections, not
passing verification: two writes used a doubled package path; implicit Local
inference and an inoutFormal namespace; reserved identifiers and constructor
case syntax; list/evaluator universe and error-type inference; record-update
layout; a higher-order any rewrite; pure/Bool simplification; and explicit
Segment rest inference. Unbounded simp_all attempts at continuation extension
hit recursion-depth limits and were replaced with small monadic inversions or
target-only simplification. Kernel decisions reduce only syntax certificates; no execution or whole
compilation was normalized. No admission, axiom or native_decide was introduced.

[observed] Verification ledger (job counts include cached/replayed dependencies):

| Command / directory | Result |
|---|---|
| `LEAN_NUM_THREADS=1 lake build S4Shape.Callee.InternalInstances --log-level=error`, `validator-s4shape/` | Pass, 4,028 jobs; all eight closed exports and the generic V2 vendor assembly. |
| `LEAN_NUM_THREADS=1 lake build S4Shape.Callee.Round3Axioms --log-level=error`, same | Pass, 4,034 jobs; all 18 new modules imported. Foreground PID 42442, 5.56 s, child peak RSS 1,669,283,840 bytes. |
| `LEAN_NUM_THREADS=1 lake env lean -M 30000 S4Shape/Callee/Round3Axioms.lean`, same | Pass, **1,068 total Callee theorem cones**, zero admissions; printed headlines use only propext, Classical.choice, Quot.sound. Foreground PID 42720, 1.10 s, child peak RSS 1,658,732,544 bytes. Includes eight explicit assignments to the exact closed InternalReplay types. |
| `npm run check`, repository root (first final pass) | Pass, 5.13 s; seven budget categories, 22/22 caps regressions, issues, 127 LLP documents / 3,090 refs / 4,999 tracked files, zero errors or unchecked refs. |
| Foreground Python new/changed-file inventory | Pass: 18 new Lean modules, 1,718 lines, largest 160 lines; zero source-cap, final-newline or trailing-whitespace errors. |
| `git diff --check`; protected-path `git diff --exit-code` | Pass; frozen validator/IR, Calls, Family, RootCells and Prep modules unchanged. |

[observed] The repository gate sees tracked files. Staging is forbidden, so it
cannot inspect the 18 new modules until the orchestrator adds them. The complete
Lean admission audit and independent inventory above cover them now; rerun the
repository gate after adding. Nothing was staged or committed. The default
package target and shared gate configuration are unchanged.

### Round-3 one-hour checkpoint

[observed] Clock (`date -u`): `2026-10-26 07:14:55 UTC`, 1h00m27s after start.
Closed: bounded syntax/provenance, explicit access-proposition permission,
nonempty active continuations, all eight live/root LocalPrefixBound instances,
S3-to-scope-local root FrozenReturns, all eight closed BodyRows/InternalReplay
exports, generic-q exports and the V2 vendor assembly over only CallSites.
The complete lane audit has passed 1,068 theorem cones with zero admissions.
There are **zero open proof goals against the three targets**.

[observed] Verification is continuing. The first repository gate and independent
scope/format inventory passed. The full S4 default is rebuilding its merged
static proof modules sequentially and has passed validation, frame, lowering,
labelled and certificate checks; resolution is in progress. The frozen S3
default and the final rebuild after whitespace cleanup remain to run. No lane
proof was abandoned or replaced by a fallback.

[inferred] Remaining proof estimate: zero. Remaining verification estimate:
20–40 minutes, depending on the shared machine's static resolution rebuilds.
Continue the foreground checks; no new theorem hypothesis is needed.

[observed] Full S4 default verification completed successfully:
`LEAN_NUM_THREADS=1 lake build --log-level=error` in `validator-s4shape/`,
**4,710 jobs**, exit 0. The foreground wrapper measured 2,063.03 s and
25,017,679,872 bytes (23.300 GiB) peak child RSS while rebuilding the merged
static modules. This includes the unchanged default V2 package audit. The
recorded lake PID was 43082; libproc sampled only its own foreground children.
No process was observed above 40 GB; the 30,000 MB heap cap remained in force.

[observed] Final Lean checks after whitespace cleanup all pass:

| Command / directory | Result |
|---|---|
| `LEAN_NUM_THREADS=1 lake build --log-level=error`, `validator/` | Pass, 4,394 jobs, 2.10 s; frozen S3 default, zero-admission and literal audits. Foreground PID 60296. |
| `LEAN_NUM_THREADS=1 lake build S4Shape.Callee.Round3Axioms --log-level=error`, `validator-s4shape/` | Pass, 4,034 jobs, 16.20 s; rebuild after the final whitespace-only source cleanup. Foreground PID 60301. |
| `LEAN_NUM_THREADS=1 lake env lean -M 30000 S4Shape/Callee/Round3Axioms.lean`, same | Pass, 0.99 s, 1,068 theorem cones / zero admissions; all eight exact closed types checked again. Foreground PID 60377. |

[observed] The sequential final wrapper's cumulative peak child RSS was
1,715,240,960 bytes; this is an aggregate for the three commands above,
not a separate per-command peak. Verification completion was clocked at
`2026-10-26 07:26:37 UTC`. The 2h15m cutoff was not reached.

[observed] Final repository gate: `npm run check` passes in 4.81 s; 22/22 caps regressions, 127 LLP documents / 3,090 references / 4,999 tracked files, zero errors or unchecked references. Final inventory: exactly 21 changed/new files (18 new Lean modules and three existing files), all under `S4Shape/Callee/`; 1,718 new Lean lines, largest 160, zero formatting or cap errors. Protected-path diffs remain empty.

[observed] All three targets are complete; no source sub-row or new EntryPair/CellMap hypothesis remains. CallSites and terminal root assembly remain separately owned integration work. No subagent, remote command, held-out input, index mutation, staging or commit was used. End (`date -u`): `2026-10-26 07:27:44 UTC`.
