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
