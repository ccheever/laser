# Frozen internal dscan bridge slices

[observed] Lane `sc-dscan-split2`, Studio B, 2026-10-31. The authoritative
interfaces are [Slices.lean](Slices.lean) and
[IdentifierRelation.lean](IdentifierRelation.lean). The outer
[Statements.lean](Statements.lean), `Rows.lean`, `Assembly.lean`, images and
existing row files are unchanged. This freezes internal proof tasks; it does
not close any of the three open rows unconditionally. No proof of
`ReplayPrinciple` is supplied here; lane K owns it.

[observed] The local `origin/main:validator-lz4w/SPLIT.md` sections “One
invariant and public loop envelope” and “Conditional assembly”, and
`Lz4W/Split/Statements.lean`, were read with `git show`. The transferable
pattern is one shared invariant plus checked assembly from local contracts.
This bridge already has finite-source progress in `LocalReplay`, so it does
not need LZ4's additional instruction-credit mechanism.

## One identifier invariant

[inferred] `IdentifierContext` fixes an actual `Run 1` and one `SShape.Run`
with `old.a = run.a` and
`old.target = Reference.state 0 run.a (Reference.state 1 run.a run.target)`.
`identifier_context` constructs this context at every admitted image-2 entry
using closed shape/Helper refinement and `SourceWitness.paired 1`. Neither
an Inline row nor a new caller completion premise is needed.

[inferred] The **only** stage-2 `related` argument to `LocalReplay` is
`IdentifierRelated c slots`, indexed by a consumed prefix of `c.old.shaped`.
It retains:

1. A split of that exact shape trace and an actual emitted-prefix witness
   from the image-2 initial state, with decoding, in-code PCs and
   `ReplayPolicy c.old.a slots` on every interior instruction.
2. The target entry snapshot, common entry regions, matching PC and SP,
   full equality of callee-saved vectors v8–v15, and image-2 runtime.
3. At a nonterminal boundary, an existential replay-node number `< 4669`,
   `OriginReplayBoundary` on the actual scalar prefix state, `ReplayLive`
   at that node's mask and `ReplayMemory` at **the same mask**. Thus the
   source origin interpreter, context, retained bytes, live private bytes
   and initialized ghosts are available to every local proof.
4. At exhaustion, `IdentifierExit`: `replayExit` live values and memory,
   token/refusal bytes **and their initialized bits**. PC/SP and full
   callee-vector agreement still hold. There is no invented interior node
   at the external return.

[inferred] `ReplayPolicy` packages step access safety, `ReservedInstruction`
and the unchanged `Footprint a slots`. The generic replay theorem therefore
returns one list carrying all `ReplayPath` path fields. Endpoint extraction
uses the final state of that same list. The history witness also lets the
existing macro lemmas recover their actual `code : List Instr` argument;
it is not a hypothesis of arbitrary target reachability.

[observed] `identifier_related_initial` in
[IdentifierInitial.lean](IdentifierInitial.lean) checks that this relation
really holds at entry, including ghosts, origins and vectors, without any
open slice. O can use this theorem for its `initial` field.

## Exact tasks, reuse and prices

[inferred] All names in this table are under `SDscan.Split.Bridge`.
Prices are remaining proof lane-hours after this interface/assembly work;
they are estimates, not measured bounds. Each new proof assignment is 1–3 h.
I has two separately provable macro assignments sharing the same invariant.
Modules are reuse candidates; no claim is made that their existing signatures
already include the new footprint obligation.

| Slice | Exact statement | Reuse under `SDscan/Split/` | Hours | Dependencies |
|---|---|---|---:|---|
| K | `ReplayPrinciple` (already frozen; owned elsewhere) | `Bridge.Statements`; Helper `Contextual` trace/append material | 1–2 | Outer statement only |
| P | `PSlice`; Q-byte adapter `quote_qload_public` is already proved | Helper `WriteScope`, `FrameScope`; Line `BaselineDomain/Path/Stores/Classify`; shape byte domains; `Bridge.PolicyAdapters` | 1–2 | No open slice |
| O | `OSlice.initial`, `OSlice.ordinary` | `Bridge.IdentifierInitial`; Inline `Replay/Boundary`, `SourceNext`, `MemoryStep`, `PureStep`, `FreeStep`, `ControlValues`, `ADRValues`, `Exit`, `Fetch` | 1–3 | P's **statement**; may prove conditionally on its supplied shape policy |
| I-helper | `IHelperSlice` | Inline `Replay/Helper/Step`, `Incoming`, `Continue`, `Join`, `JoinHomes`, `MacroMemory`; `Origins/AtHelper`; scalar-helper local paths | 1–2 | Same fixed relation and supplied P policy; no O/K proof dependency |
| I-inline | `IInlineSlice` | Inline `Replay/InlineStep`, `Incoming`, `Continue`, `Join`, `JoinHomes`, `MacroMemory`; `Origins/AtInline`; scalar inline paths | 1–2 | Same fixed relation and supplied P policy; independent of I-helper |
| E | `ESlice` | Shape `Split.path_lift_of_rows`; `SPromote.Observation.checked`; Inline `Replay/Exit`, `Pure`; context's canonical entry equalities | 1–2 | The exhausted **relation**, not an I proof |
| X1 | `X1Slice.ordinary`, `X1Slice.terminal` | Quote `ContextBoundary.context_step`, `OrdinaryPair`, `Terminal.terminal_result`, `TargetPath`, `Finish` | 1–2 | Source step/suffix footprint supplied explicitly; no stage-2 proof dependency |
| X2 | `X2Slice` | Quote `Macro.macro_of_entry`, `EntryPair`, `CommonLoop`, `Loop`, `HitAction`, `ExhaustAction`, `EntryExhaustAction`, `SourceExhaust`; `Bridge.quote_qload_public` | 1–3 | `Future`, `ContextBoundary`, `QuoteEntryFacts` and source suffix policy; no X1 or stage-2 proof dependency |
| Q/L/G integration | Existing `quote_of_stage_replay`, `line_of_stage_replay`; new `headline_of_slices` | `Bridge.QuoteAssembly`, `LineAssembly`, `Audit`, `SlicesAudit` | 1–2 combined | Closed slice proofs and K |
| **Revised total** | **Includes K and final integration; excludes this statement-freeze lane** | | **9–20** | RESPLIT: **10–20** |

[inferred] The small lower-bound reduction credits the now-checked internal
assemblies and entry/Q-byte adapters. The upper bound stays at 20 h because
the two independent I contracts together are priced 2–4 h, versus RESPLIT's
combined 2–3 h. No proof-cost speedup is claimed from freezing alone.

[inferred] P, O, both I macros, E, X1 and X2 can now be proved in parallel
against these signatures. O/I consume P's policy **as an argument**, so they
need not wait for its proof. X1/X2 consume the actual source policy and
entry facts **as arguments**, so they need not wait for IdentifierBridge.
Assembly waits for K/P/O/I/E to produce stage 2; then the already-checked
Quote extension applies X1/X2 to produce stage 3. Q requires only stage 2;
Line requires stage 3. Heavy Lean checks still serialize on this machine.

## Checked conditional assembly

[observed] [IdentifierAssembly.lean](IdentifierAssembly.lean) proves
`identifierBridge_of_slices` from exactly `ReplayPrinciple`, `PSlice`,
`OSlice`, `IHelperSlice`, `IInlineSlice` and `ESlice`. Its dispatch is
total: scalar PC at helper word **1832**, at wrapper word **3360**, or an
ordinary step. Every branch returns the literal `LocalReplay.step`
conclusion (`IdentifierAdvance`), including positive consumed source length.
There is no additional global I induction left for a slice author.

[observed] [QuoteSlicesAssembly.lean](QuoteSlicesAssembly.lean) proves
`quoteExtension_of_slices : X1Slice → X2Slice → QuoteExtension`.
`quote_transfer_with_policy` is the existing
`Quote.transfer_of_source_facts` traversal with a suffix policy threaded
through its ordinary, terminal and macro branches. Source consumption uses
the existing `Future.consume`; termination uses its actual shorter suffix.
Complete target policies append with the corresponding `TargetPath`.

[observed] Stage-3 admission is constructed with `SourceWitness.paired 2`
after applying the conditional Inline adapter to IdentifierBridge.
Stage 2 is instantiated at that Run's actual `Quote.sourceInitial`.
Decode-prefix uniqueness transfers its policy to the source path used by
the traversal; completion uniqueness identifies the **same shape witness's**
observation with `run.observation`. Nested scalar overlays give the stage-3
shape initial state definitionally.

[observed] `quote_source_facts` derives Quote's `SourceFacts` through the
existing stage-2 read/store adapters and saved-link/root/trim monitors.
It has no independent source-flow, quote-limit or memory hypothesis and
does not use `Stores → source_flow → Stores` circularly.

[observed] [SlicesAudit.lean](SlicesAudit.lean) proves `headline_of_slices`
by applying the unchanged `Bridge/Audit.lean` to the two assemblies. All
open tasks are explicit hypotheses. Neither the outer bridge statement nor
the headline needs alteration. Only standard axioms occur in the checked
assembly: `propext`, `Classical.choice`, `Quot.sound`.

## Falsity review and coverage

[observed] [SlicesChecks.lean](SlicesChecks.lean) kernel-checks the actual
160-instruction empty-input trace on images 0, 2 and 3. Its finite Boolean
footprint checker has a proved soundness theorem to the **exact** `Footprint`
definition; it checks every read byte and every indirect-store byte against
both consumer home lists together. Existing `ExampleStage0/2/3.completion`
prove that these are actual returning executions. These tests are finite
evidence, not proofs of the universally quantified slices.

| Statement | Falsity evidence and remaining reasoning |
|---|---|
| `PSlice` | [observed] `scalar_empty_policy` checks every access of the actual scalar empty run with the combined Quote/Line slots, whose `GoodSlots` is proved. `quote_qload_public` proves the whole 16-byte source range for every admitted Run 2 and cursor ≤ n, including cursor=n. [inferred] General P must still use shape's actual byte domain and generalized borrowed-cell classification for arbitrary traces; safe-access permission alone cannot supply it. Saved-link direct reads remain in the read obligation. |
| `OSlice` | [observed] `identifier_entry_inhabited` instantiates the entire shared relation on `ExampleRun.run 1`; `identifier_empty_policy` and `identifier_empty_endpoint` check the actual target path. [inferred] Nonterminal steps use the actual source origin successor plus `ReplayFacts`; memory/pure/control/ADR adapters must restore all common fields. The final RET must choose `IdentifierExit`, not ask for a nonexistent next origin node. These examples do not establish the relation at every interior cut. |
| `IHelperSlice` | [observed] `identifier_macro_coordinates` checks nodes 4420→4421 at words 1832→1889; `identifier_join_home_masks` proves the helper join has demanded homes. Existing `helper_replay_step` already supplies the actual scalar split, target decode/in-code/safety/reserved/runtime, same-mask live/memory and actual origin continuation. [inferred] The new proof must add every interior footprint and preserve entry/SP/vectors/history. Its source origins and demanded descriptor cells supply the Q-load pointer/bounds; dirty helper homes are discarded only by `replay_helper_home_dead`, other demanded homes by `replay_helper_home_carry`. No existing admitted nonempty macro example was found in the named example suite; the empty trace does not exercise this macro. |
| `IInlineSlice` | [observed] Nodes 1988→1989 are checked at wrapper 3360→3446, not at 3361. Existing `inline_replay_step` returns same-mask live/memory and `OriginReplayBoundary` at that join. [inferred] `Origins/AtInline`, `replay_inline_home_dead/carry` and the actual scalar split provide its learned bounds/call context; new interior policies must cover setup, vector loops and scalar tails. The empty example does not exercise this macro. |
| `ESlice` | [observed] `identifier_empty_endpoint` checks all three endpoint fields on the actual returned image-2 state. `scalar_exit_mask_is_insufficient` corrupts v8 in that reachable final state's copy: scalar `ReplayLive replayExit` still holds, but the full ABI fails. [inferred] This is why the shared relation explicitly carries full v8–v15 agreement, SP, the original entry, output bytes and initialized ghosts. Shape's existing endpoint then supplies the return, observation and source ABI; x0/x1/x2/x18/x19–x30 are in `replayExit`. The corrupted copy is a counterfactual state, not a claimed reachable target. |
| `X1Slice` | [observed] `quote_entry_inhabited` exhibits the existing contextual boundary and actual Future on `ExampleRun.run 2`; `quote_empty_policy` and `quote_empty_endpoint` cover the target empty trace. [inferred] `context_step` already restores the boundary. Its checked live uses transfer access addresses, allowing the supplied source footprint to transfer. The terminal field must retain the same `FutureResult` observation/ABI relation, not just a target RET. Empty execution checks ordinary paths but not all instruction forms or contextual successors. |
| `X2Slice` | [observed] Existing `ScanOutcome` requires a real nonempty scalar segment and re-establishes `ContextBoundary` at **3677 or 761**. The entry facts explicitly retain source descriptor, logical limit, open-quote state and saved return at word 738; `quote_qload_public` closes the 16-byte source-domain adapter. [inferred] `macro_of_entry`'s existing loop/hit/exhaustion cases provide the local execution, but footprint instrumentation must include setup, classify, advance, hit, refusal and recovery through caller 761. A certificate ending at physical word 3719 is insufficient. Empty input does not enter this macro; no universal footprint claim is inferred from that example. |

[observed] One proposed review check was false and was corrected before
freezing: `(InlineIdent.replayRow 1989).live / 2^64 ≠ 0` fails.
The correct checked fact is **zero at node 1989, nonzero at node 4421**.
Line's `Prior.Private.joins_demand` separately states `0x9ffff00` at physical
3446 (and other joins). That is a different, context-free analysis with a
different home-key space. Inline's contextual `replay_inline_home_dead`
certificate permits its dirty homes to differ at its join.

[inferred] Consequently RESPLIT's sentence about carrying the nonzero Line
join mask “inside the identifier replay relation” must not be read as an
equality of these masks. The frozen relation uses the **actual Inline mask**
for both live registers and `ReplayMemory`, including retained bytes and
demanded homes; it never substitutes a guessed zero mask at every join.
Line's conditional adapter consumes the complete stage-3 footprints, not a
reconstructed `Line.Prior` private-state relation. No outer statement change
is required. This distinction is material for both I proof authors.

[observed] Other reviewed failure modes are explicitly excluded: no pool
padding extension from 309 to 312 bytes; no assumption of target data
safety from address provenance; no existential observation chosen at an
endpoint; no mixing code lists for ABI and footprints; no source/target
instruction-count equality; no discarded recovery corridor; and no zero
private-demand mask imposed at all joins.

## Reproduction

[observed] All Lean commands below run inside `validator-dscan/`, serially,
under the supplied guard with one job/thread. Only the modules needed for
the new contracts, assemblies and falsity probes are requested.

```sh
LAKE_JOBS=1 LEAN_NUM_THREADS=1 python3 ~/projects/laser-lanes/_orch/lean-guard.py raw/split2-final.log lake build SDscan.Split.Bridge.SlicesAudit SDscan.Split.Bridge.SlicesChecks
```

[observed] Repository checking uses RESPLIT's root-scoped isolated index.
Run the following from this worktree's repository root. All temporary index,
object and shim files stay ignored under `validator-dscan/raw/`; fixture
repositories keep their own indexes. The real index is never staged.

```sh
python3 - <<'PYSETUP'
from pathlib import Path
import subprocess
root = Path.cwd()
raw = root / 'validator-dscan/raw'
common = Path(subprocess.check_output(['git', 'rev-parse', '--git-common-dir'], text=True).strip())
common = (root / common).resolve()
(raw / 'split2-check-bin').mkdir(parents=True, exist_ok=True)
(raw / 'split2-check-objects').mkdir(parents=True, exist_ok=True)
(raw / 'split2-check-bin/git').write_text(f'''#!/bin/sh
if [ "$(pwd -P)" = "{root}" ]; then
  GIT_INDEX_FILE="{raw}/split2-check-index" \\
  GIT_OBJECT_DIRECTORY="{raw}/split2-check-objects" \\
  GIT_ALTERNATE_OBJECT_DIRECTORIES="{common}/objects" \\
  exec /usr/bin/git "$@"
else
  exec /usr/bin/git "$@"
fi
''')
(raw / 'split2-check-bin/git').chmod(0o755)
PYSETUP
(
  export GIT_INDEX_FILE="$PWD/validator-dscan/raw/split2-check-index"
  export GIT_OBJECT_DIRECTORY="$PWD/validator-dscan/raw/split2-check-objects"
  export GIT_ALTERNATE_OBJECT_DIRECTORIES=/Users/ccheever/projects/laser/.git/objects
  git read-tree HEAD
  git add -- validator-dscan/SDscan/Split/Bridge
  git diff --cached --check
)
env -u GIT_INDEX_FILE -u GIT_OBJECT_DIRECTORY -u GIT_ALTERNATE_OBJECT_DIRECTORIES PATH="$PWD/validator-dscan/raw/split2-check-bin:$PATH" npm run check > validator-dscan/raw/split2-check.log 2>&1
PATH="$PWD/validator-dscan/raw/split2-check-bin:$PATH" git diff --check
PATH="$PWD/validator-dscan/raw/split2-check-bin:$PATH" git diff --cached --check
```

[observed] Final validation results:

| Check | Result | Log |
|---|---|---|
| Guarded build of `SlicesAudit` and `SlicesChecks` | PASS; warm 2.5 s, peak 0.22 GB; the preceding concrete-check compilation took 40.1 s, peak 5.90 GB | `raw/split2-final.log`, `raw/split2-checks-08.log` |
| New assembly and probe axiom inventory | Only `propext`, `Classical.choice`, `Quot.sound`; no error placeholder in the final checked inventory | `raw/split2-final.log` |
| Root-scoped isolated-index `npm run check` | PASS; 22/22 caps regressions, issue formatting, 130 LLP documents; zero reference errors/unchecked | `raw/split2-check.log` |
| Worktree and isolated staged whitespace | PASS | Commands above |
| New-source scan and local documentation links | PASS; no forbidden proof shortcut or axiom declaration, every new file ≤1,500 lines | Local Python checks |
| Frozen outer files | Byte-identical to HEAD; hashes match RESPLIT | Local SHA-256 comparison |

[observed] Frozen internal source SHA-256 values:

- `Slices.lean`: `ce5c31267e8af2439c253b03896fcc1054cc32959d88726ebd119e3738d604e1`
- `IdentifierRelation.lean`: `5183bc4ea2f13ef9531726b338397a3e3df08974ec947fc2984aaf67b38690f2`

[observed] Development failures are retained in `raw/split2-*.log`:
reserved Lean field/local names and entry-overlay rewriting were repaired;
the falsely assumed nonzero Inline join mask was replaced by the actual
checked two-join facts above. No failure required changing an outer frozen
statement. No commit, real-index staging, network, remote command, clone,
stash or agent was used.

## Governing context

[observed] `llp-orient` and `style` were read. Foundation is empty; the
root/current LLPs remain Draft. Governing references are LLP 0002.003
[§3.1](../../../../llp/0002.003-validated-native-backend.rfc.md#31-the-theorem-and-its-trusted-base)
and [§3.3](../../../../llp/0002.003-validated-native-backend.rfc.md#33-the-proved-boundary-and-the-timed-boundary).
This requested statement freeze changes no caller contract, image bytes,
observation, ABI or existing proof row, and adds no gate or tracker.
Hand-off: the proof slices above; no LLP maintenance action is required.
