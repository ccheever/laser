# Direct-scan resplit around a reusable execution bridge

[observed] Design handoff by Codex, lane `sc-dscan-resplit`, Studio B,
2026-10-31. The four frozen rows and their headline assembly are unchanged.
All three previously open rows remain open unconditionally. New Lean files
under `SDscan/Split/Bridge/` contain definitions of the missing shared tasks
and conditional checking adapters; no `StageBridge` proof is supplied.

## Recommendation

[inferred] Choose a bounded combination of (b) and (a): **one reusable
macro-consuming replay interface, implemented first for image 2, then extended
through Quote to image 3**. Permit imports of existing local proof libraries
across the old row fence. Finish Inline from the image-2 replay; discharge
Quote's source-memory premises from that same replay; instrument Quote's
existing transfer to retain footprints for Line. Do not start a fresh
all-cuts simulator or three independent provenance inductions.

[inferred] Budget **10–20 additional lane-hours including integration**, with
a working expectation near 14 hours and substantial uncertainty. This is a
reduction from the reports' independent **12–24 proof-hours**, or **13–27 hours**
with the original 1–3-hour integration allowance. The saving is a forecast,
not a checked speedup or an upper bound. The main saving is deleting duplicate
stage-1 shadow execution and earlier-substitution proofs; a generic statement
alone saves nothing.

[observed] There is an additional cheap reuse absent from Inline's proposed
continuation: `HelperIdent.proof` can identify the source-stage-1 observation
with a shape completion's observation. The new `Bridge.inline_observation`
adapter constructs the actual `Run 0` at `Reference.state 1 run.a run.target`
and uses completion uniqueness. This needs no stage-1 prefix correspondence.
[inferred] Consequently Inline needs **one shape-to-image-2 replay**, rather
than its proposed coupled shadow/target induction. Its shadow modules can be
left as proved auxiliary results; deleting or rewriting them is unnecessary.

## Diagnosis checked against the modules

[observed] All four `REPORT.md` files were read in full. The relevant actual
interfaces, rather than their timing headlines, are:

| Row | Existing closed work | Actual missing boundary |
|---|---|---|
| Helper | `proof : HelperIdentRow`; `Contextual.trace_of_gate`, `gate_transfer`, `Bridge.append`, `at_pair` | None. The contextual source is shape; its `Run 0` relations are specialized. |
| Inline | `inline_replay_step`, `helper_replay_step`, ordinary memory/pure steps, actual origin interpreter, local macro continuations | Global shape-to-image-2 replay, endpoint, and identification of the supplied source observation. |
| Quote | `proof_of_memory`; complete encoded local macro and whole-run conditional transfer | `ReadSites.RemainingReads` and `MemoryPremises.Stores` on actual source-stage-2 prefixes. |
| Line | `proof_of_indirect_provenance`, `proof_of_reduced_baseline_bridge`, complete local LF macro, startup and empty case | Indirect read domains and protected stores after inherited substitutions. |

[observed] Helper's contextual namespace is in files such as `Trace.lean`,
`Bridge.lean` and `ContextPairStep.lean`; there is no file named
`HelperIdent/Contextual.lean`. `Contextual.Bridge` appends located safe
fragments; `trace_of_gate` consumes a positive number of instructions from
the actual remaining source trace. Its gate is caller word 2127, not a
generic theorem at any scan entry. `AtPair.lean` supplies
`HelperIdent.at_pair`, which preserves the actual byte-at call's return,
retained memory and initialized result cell.

[observed] Inline's `Replay/InlineStep.lean` and `Replay/Helper/Step.lean`
already export local replacements with source split, target decode/code-PC,
safety, reserved registers, runtime, live demand, demanded memory/ghosts and
origin-context continuation. The packaged ordinary steps in `MemoryStep.lean`
and `PureStep.lean` name image 2. They need assembly, not fresh classifier
proofs. `Replay/Shadow*.lean` and `Helper/ShadowStep.lean` are additional work
that the observation adapter makes unnecessary for the recommended route.

[observed] Quote's `Baseline.initial_run` supplies admission of shape, not a
prefix relation. `MemoryPremises.source_flow` depends on `Stores`; using it
to prove `Stores` would be circular. `source_writes_common` protects common
image/data bytes, not the named private homes. Canonical access permission
alone also does not imply a common read domain; the delivered obstacle
lemmas explicitly rule out those shortcuts.

[observed] Line's first-obstruction mirror stops at exactly 1832, 3361 and
3669. It reaches exits 1889, 3446, 3677/3719 but does not restore the scalar
live/private-word relation there. Its checked join private-demand mask is
`0x9ffff00`, not zero; 18 inline spill cells remain demanded. The generic
root/return monitors already remove the need for a new cursor or saved-link
assumption once store scope is available.

[inferred] The orchestrator's diagnosis is substantially correct. The
repeated work is actual-prefix correspondence and memory provenance through
earlier substitutions. It is not missing NEON semantics. A qualification is
essential: a closed row's existential completion does **not** export its
internal simulation relation. Merely allowing `import HelperIdent.Proof`
does not turn `Contextual.Pair run0 ...` into Inline's relation or solve
Quote/Line's provenance premises. The already-paid Inline helper replay is
the cheaper stage-2 macro adapter than retrofitting all of Helper's caller
simulation to arbitrary stages. Reuse Helper's closed theorem for observation
now; use its contextual machinery as a reference and low-level library.

## Frozen statements

[observed] The authoritative exact Lean definitions are in
[`Bridge/Statements.lean`](SDscan/Split/Bridge/Statements.lean). They use the
existing `Image`, `EntryInput`, `FragmentV1Machine.State`, `SShape.Run`,
`Word.Decodes`, `Word.Safe`, `Word.InCode`, `ReservedInstruction`,
`ABIFrame`, `Arm64.Conformance.stores` and `SPromote.Scope.Outside` types.
Neither frozen `Run` nor any caller contract gains a field.

[inferred] These are frozen **task types**. Future implementations should
export `replay_principle : ReplayPrinciple` and `stage_bridge : StageBridge`;
those declarations do not currently exist. All open hypotheses are ordinary
explicit propositions. Definitions of them introduce no axioms.

```lean
def ReplayPrinciple : Prop := ∀ (source : List Instr) (image : Image)
    (initial : FragmentV1Machine.State)
    (related : List Instr → FragmentV1Machine.State → Prop)
    (policy : Instr → FragmentV1Machine.State → Prop),
  LocalReplay source image initial related policy →
    ∃ emitted, EncodedPath image policy emitted initial ∧
      related source (Word.execute emitted initial)

def StageReplay (stage : Fin 4) (slots : List Nat) : Prop :=
  ∀ (a : EntryInput) (memory : Mem) (initial : FragmentV1Machine.State),
    InputContract lexerS3 a memory →
    MachineEntry lexerS3 (before stage).machine.mem (before stage).machine.initialized
      (before stage).machine.reg a memory initial →
    ArtifactEntryFor lexerS3 (before stage).toArtifact a initial →
    ∃ old : SShape.Run, old.a = a ∧ old.target = scalarInitial stage a initial ∧
      Nonempty (ReplayPath stage a initial old.observation slots)

def StageBridge : Prop := ∀ stage : Fin 4, (stage = 2 ∨ stage = 3) →
  ∀ slots : List Nat, GoodSlots slots → StageReplay stage slots

def IdentifierBridge : Prop := ∀ slots : List Nat, GoodSlots slots → StageReplay 2 slots

def QuoteExtension : Prop := IdentifierBridge →
  ∀ slots : List Nat, GoodSlots slots → StageReplay 3 slots
```

[inferred] I+E implement `IdentifierBridge`; X1+X2 implement `QuoteExtension`.
`stage_bridge_of_components` in `Bridge/Audit.lean` checks their
composition into `StageBridge`. This split allows Quote extension work to
proceed against an explicit identifier-certificate hypothesis.

[observed] `scalarInitial 2 a s` is exactly
`Reference.state 0 a (Reference.state 1 a s)`; stage 3 adds
`Reference.state 2 a s` inside those overlays. Stage means the source image
number, not the row being finished: `before 2 = after 1`, and
`before 3 = after 2`. No replay of final image 4 is needed to unblock Line.

[inferred] `LocalReplay` is the generic local-to-global interface. It fixes
an actual finite source instruction list and a relation indexed by its
consumed prefix. Every step splits the remaining source into a **nonempty**
consumed segment and a suffix, supplies an emitted path with actual decoding,
code-PC validity and policy at **every interior instruction**, then restores
the relation at the enlarged consumed prefix. Strong induction on remaining
source length gives `ReplayPrinciple`. The policy is a parameter so that
fetch-only auxiliary paths need not assume data safety. Actual stage
instances must additionally deliver all `ReplayPath` fields.

[observed] `ReplayPath` names one instruction list, with decode, safe access,
code-PC, reserved-register, returned-PC, observed-result and ABI fields.
Its observation is that of the reconstructed shape Run. Its `footprints`
field is `PolicyPath (Footprint a slots) code initial` on that same list.
Thus no completion clause can be assembled from a different path.

[inferred] `Footprint` requires all data-read bytes to satisfy `PublicByte`
and every store that is not a direct `[x6 + offset]` store to avoid `slots`.
`PublicByte` means outside the fixed 24,420-byte image or in its existing
309-byte constant pool. This is stronger than Quote's 312-byte common-pool
relation and matches the already proved shape byte domain. It makes no new
read-permission claim about pool padding. Direct frame writes are handled
by each consumer's existing finite certificates and home monitors.

[inferred] `GoodSlots` requires aligned eight-byte homes inside the existing
25,904-byte frame and disjoint from `SPromote.Context.proposal.taken`.
This exposes the useful stronger shape store classification: an indirect
store is outside private frame bytes or touches one of the nine borrowed
cells. Generalizing that classification once supports both consumers,
without baking either row's changing home list into the simulator.

[observed] The exact consumer sets are
`Quote.MemoryPremises.protectedHomes` and `Line.protectedSlots`.
`quote_slots` and `line_slots` check their `GoodSlots` conditions in the
kernel. Inline needs the empty set. The consumer statements are:

```lean
theorem inline_of_stage_replay (bridge : StageReplay 2 []) : InlineIdentRow
theorem quote_of_stage_replay
    (bridge : StageReplay 2 Quote.MemoryPremises.protectedHomes) : QuoteRow
theorem line_of_stage_replay
    (bridge : StageReplay 3 Line.protectedSlots) : LineRow
```

## How the open obligations follow

[observed] `Prefix.lean` proves `prefix_policy`. A decoded replay returning
outside the image contains every proposed fetched in-code prefix, by
determinism of decode/execute. It transfers the path policy to that prefix's
next instruction. This is not an assumption that two instruction counts or
PC-by-PC traces match. It also covers a prefix recovered from a separately
supplied `MachineCompletion`. `located_prefix_policy` adapts the truthful
intention view used by Quote; it derives actual fetch from placement and
safe prefix execution. Sparse gap images need no full-image decoder claim.

[inferred] **Inline.** Instantiate `LocalReplay` against `old.shaped` and
the image-2 initial state. At nonterminal boundaries retain the existential
replay-node number, `OriginReplayBoundary old number` on the actual scalar
state, `ReplayLive (replayRow number).live`, `ReplayMemory` at the same mask,
matching PC/SP/entry regions, and target runtime. At exhaustion retain the
exit live/output/ghost and ABI facts instead of an invalid interior-node
obligation. Use `origin_replay_initial/current/next`, existing initial
relations, memory/pure/control/ADR steps, `helper_replay_step` and
`inline_replay_step`. Consume whole scalar macro paths at 1832 and **3360**.
The latter is the local wrapper entry; 3361 is Line's first changed-word
obstruction. Do not normalize those two coordinates into the same site.

[inferred] The local Inline steps' `run : Run 1` argument is available at
an arbitrary admitted image-2 entry: use `refines_of_transfer 0` with shape
and closed `HelperIdent.proof`, then `SourceWitness.paired 1` and its entry
equalities. `InlineIdent.original_run` reconstructs the matching shape Run.
This construction assumes no unproved Inline row and adds no source
completion to the caller contract.

[observed] `InlineAssembly.lean` checks the downstream endpoint reduction:
shape's existing path-lift supplies its completion; `inline_observation`
pushes that observation through closed Helper into the actual source-stage-1
completion; the image-2 `ReplayPath` gives the requested completion via
`Word.completion_of_path`. No new stage-1 shadow is a premise.
[inferred] Proving the endpoint fields of the stage-2 certificate remains
part of the bridge implementation; `ReplayLive replayExit` alone is not a
finished observation or ABI theorem.

[observed] **Quote.** `QuoteAssembly.lean` instantiates stage 2 at the actual
`Quote.sourceInitial run`, using `Reference.admitted`, `.machine`, and
`.artifact`. `quote_source_footprint` converts each `SourceReachable` state
and physical site into that replay's prefix policy.
`quote_remaining_reads` supplies exactly `ReadSites.RemainingReads`, including
all quantified events/bytes; `quote_stores` supplies exactly
`MemoryPremises.Stores`. The implementation passes both to the existing
`Quote.proof_of_memory`. It assumes neither premise as a separate field.

[observed] Existing `reads_of_remaining` discharges sites 79, 3672 and 3691
from the store premise. Existing `MemoryPremises.quote_limit` then derives
the quote limit through saved links, root guard, trim arguments/results,
call contexts and caller reloads. The bridge does not assume absence of LF
from UTF-8 validity, nor an independently postulated trimmed-end invariant.

[inferred] **The extension needed for Line.** Reuse Quote's existing
`transfer_of_source_facts` traversal with its `ContextBoundary`. Retain the
stage-2 source prefix policy and append target footprints at every ordinary
step and every local macro instruction. Ordinary addresses/payloads come
from the existing live-register relation; the quote Q load gets its bounded
source origin from `QuoteEntryFacts` and the existing guarded scan. Read-only
native instructions introduce no indirect stores. The refusal/recovery
instructions must also retain store footprints; do not stop at a NEON mask
lemma or at the first physical exit. `ScanOutcome` actually rejoins at 3677
or caller 761, incorporating the exhaustion corridor through 3719.

[inferred] This extension produces `StageReplay 3 slots` from stage 2, using
completion uniqueness again to retain the same shape observation. It needs
no new shape-versus-all-three-scans induction. In particular, stage 3 may
depend on stage 2 and the existing Quote transfer, while Quote's closed row
depends only on stage 2. There is no `Stores → source_flow → Stores` cycle.

[inferred] For the stage-3 local Quote transfer's `run : Run 2`, obtain the
source image-2 refinement from the stage-2 Inline adapter and frozen
`refines_of_transfer 1`, then call `SourceWitness.paired 2`. The stage-2
certificate is instantiated again at that Run's actual source overlay;
its shape witness is also the stage-3 witness because the scalar overlays
nest definitionally. This accounts for the admission and observation
dependency instead of assuming a reusable Run already exists.

[observed] **Line.** `LineAssembly.lean` applies the stage-3 prefix policy to
each actual `Line.History` of the supplied source trace. `line_public_byte`
maps the generic byte domain to `Line.SharedByte`, using the actual overlay
outside the image and canonical pool matches inside it. `line_indirect`
supplies exactly `Line.IndirectProvenance`, then calls the existing
`proof_of_indirect_provenance`. This deliberately takes that smaller public
interface instead of requiring exact baseline-store occurrence witnesses
from `ReducedBaselineBridge`.

[inferred] Provenance at **1832** and **3361** is discharged by the stage-2
certificate and carried unchanged through Quote; provenance at **3669** and
its gap/recovery instructions is discharged by the instrumented Quote
extension. All later visits receive the same policy by actual prefix
uniqueness. Line's old `Prior` mirror need not resume manually at 1889/3446/
3677/3719. Its proved descriptor, root cursor and saved-link monitors consume
the resulting protected stores for repeated root visits. The nonzero private
join mask is respected inside the identifier replay relation; it is never
discarded by the footprint abstraction.

## Imports and ownership

[inferred] Relax only the old cross-row library fence. Keep `Rows.lean`,
`Assembly.lean`, all images and the caller contract frozen. Put new shared
implementation under `Bridge/`; future closed-row wrappers may import it.
Do not copy another row's proof family a second time.

| Consumer / slice | Permitted dependencies [inferred] |
|---|---|
| Generic replay/prefix kernel | `Bridge.Statements`, common execution/runtime/completion infrastructure; Helper's trace/append lemmas as source material. |
| Stage-2 implementation | Inline `Origins`, `Original`, `Replay`, scalar/local helper and inline libraries; Helper `Proof` for source observation and admission; Helper contextual/At libraries where genuinely useful. |
| Inline endpoint wrapper | Stage-2 certificate, `Bridge.Observation`, shape's closed path lift. No Quote or Line proof. |
| Quote wrapper | Stage-2 certificate, `Bridge.QuoteAssembly`, existing Quote `Proof`. No stage-3 certificate or Line proof. |
| Stage-3 implementation | Stage-2 certificate and existing Quote local/transfer libraries plus its memory-premise adapter. No Line proof. |
| Line wrapper | Stage-3 certificate, `Bridge.LineAssembly`, existing Line indirect-provenance/completion infrastructure. |

[inferred] Existing checking adapters import row modules and therefore sit
**above** them. Do not make an existing `Quote.Proof` import
`Bridge.QuoteAssembly`, which already imports it. The same applies to other
wrappers. Implementations should import their narrower local modules; do
not import `InlineIdent.Checkpoint`, `Quote.AuditAll` or `Line.Proof` simply
to obtain every lemma.

## Slices, prices and dependencies

[inferred] Prices are additional proof lane-hours on this merged worktree,
excluding this design session. Each slice has a single reviewable output.
The exact source filenames below are reuse candidates, not claims that
their specialized theorems can be instantiated without adapters.

| Slice | Output and existing material | Hours | Depends on |
|---|---|---:|---|
| K | Prove `ReplayPrinciple`; use Helper `Contextual.trace_of_gate`, `Bridge.append` and the new generic statement. Retain positive source progress and all interior policies. | 1–2 | Frozen statements |
| P | Shape access-policy adapter, generalized good-slot store scope and Q-load source-byte adapter. Reuse Helper `WriteScope`, `FrameScope`, Line `BaselineDomain/Path/Stores/Classify`, shape memory byte domain. Handle saved-link direct reads explicitly. | 1–2 | Frozen statements |
| O | Package Inline ordinary memory/pure/control/ADR steps and initial/terminal cases as local replay steps with footprints. Existing origin/call-context certificates stay intact. Image-1 shadow generalization is omitted. | 1–3 | P interface |
| I | Assemble **stage 2 for all GoodSlots** with helper and inline macro steps, actual source splits, all interior footprints and relation joins. Reuse Inline `Replay/Helper/Step`, `InlineStep`, macro memory/continuation lemmas; Helper `AtPair`/caller lemmas are backup, not a new simulation assignment. | 2–3 | K, P, O |
| E | Finish stage-2 observed-result/ABI fields from `replayExit`, retained outputs/ghosts and reserved state; export Inline through the checked observation adapter. | 1–2 | I; can prepare during I |
| Q | Export Quote from stage 2; replay the checked `QuoteAssembly` adapter and audit the precise home/read interfaces. No new global Quote induction. | 1 | E |
| X1 | Ordinary-step footprint preservation for image 2→3, retaining the existing Quote boundary and source prefix policy. | 1–2 | P interface; prepare before E |
| X2 | All quote macro/recovery interior footprints; instrument the existing traversal and export **stage 3 for all GoodSlots**. This is the second part of the actual shared bridge proof. | 1–3 | E, Q, X1 |
| L | Export Line using the checked indirect-provenance adapter; audit repeated visits and existing root/return monitors. No new three-substitution mirror. | 0–1 | X2 |
| G | Compose frozen four-row assembly, explicit module builds and axiom/statement/whitespace/repository checks. | 1 | E, Q, L |
| **Total** | **Actual stage bridge is proved by I+E and X1+X2, not by merely proving K.** | **10–20** | |

[inferred] K, P and the preparation of X1 can run in parallel in future
separate lanes. O starts against P's fixed interface; I follows K/P/O.
Endpoint preparation can overlap I. Quote closure and X1 completion follow
stage 2; stage 3 is the unavoidable dependency before Line closure. Q/L are
short integration slices because their conditional adapters are supplied
here, rather than nominal 1–3-hour new proof assignments. On three future
proof lanes, a plausible critical path is roughly **8–16 wall hours**;
available RAM and serialized heavy Lean checks can lengthen it. No agents
were used in this design lane.

[inferred] The principal uncertainty is P/O/I: packaging demanded homes,
actual return contexts and endpoint state into one invariant. If the existing
Inline local steps cannot preserve the chosen policy without another large
certificate, use their already checked origin classifier to prove footprints
at each ordinary source step and transfer addresses. Do not strengthen `Run`
or assume target reachability. Reprice before another seven-hour opaque row.

## Alternatives

| Route | Assessment [inferred] | Remaining price [inferred] |
|---|---|---:|
| (a) Sequential imports of whole row theorems only | Helps Inline observation immediately, but leaves source-prefix provenance hidden. No sufficient bridge follows just from `Refines`. | No defensible improvement over 12–24 proof-hours. |
| (a) Sequential exports of stronger simulation certificates | Correct and usable. With a common replay/policy interface this is the recommended route; without one it risks another specialized relation adapter at each stage. | Roughly 11–23 including integration; low confidence. |
| (b) New universal four-cut framework | Logically possible if local hypotheses include interior footprints, contexts and endpoint framing. Existing local equivalences alone do not supply those conditions. Generalizing all image/row-specific monitors would spend more than this finish needs. | Roughly 14–28 including integration; low confidence. |
| Bounded shared bridge recommended here | Reuses Inline's actual image-2 steps, removes its shadow, and extends Quote's existing traversal once. | **10–20 including integration.** |
| (c) Independent continuations exactly as reported | Inline 3–6, Quote 3–6, Line 6–12; no bridge reuse credited. Most proof work can run in parallel but repeats inherited substitutions. | **12–24 proof-hours; 13–27 with integration.** |

[inferred] Option (c) remains a reasonable fallback if minimum calendar
latency with independently funded lanes matters more than total proof cost.
Its estimates also have substantial uncertainty, especially Line's 6–12.
The shared route is the cheapest justified reuse identified in these modules;
it does not promise that the generic bridge costs less than one whole row.

## Governing context and validation

[observed] `llp-orient` and `style` were read. Foundation is empty; root and
current design remain Draft. Governing scope is LLP 0002.003
[§3.1](../llp/0002.003-validated-native-backend.rfc.md#31-the-theorem-and-its-trusted-base),
[§3.3](../llp/0002.003-validated-native-backend.rfc.md#33-the-proved-boundary-and-the-timed-boundary),
[§3.4](../llp/0002.003-validated-native-backend.rfc.md#34-producers) and
[§11.8 decision 7](../llp/0002.003-validated-native-backend.rfc.md#118-s4-the-route).
LLP 0002.003.001 [§7.11–§7.13](../llp/0002.003.001-s4-search-record.research.md#711-route-b-layer-3-recipes-proved)
records the prior image composition and trusted-base boundary. Keep the
canonical headline, exact bytes, common observation and complete ABI.
This user-requested design adds no process gate or tracker. Hand-off: none.

[inferred] If adopted, update `SPLIT.md`'s import fence and remaining prices,
then the affected row reports as proofs land. No headline status should
change before an unconditional bridge and all four rows actually exist.

[observed] The new conditional assemblies for **Inline, Quote, Line and the
unchanged headline all build**. Their printed axiom sets contain only
`propext`, `Classical.choice`, and `Quot.sound`. `StageBridge` and
`ReplayPrinciple` remain explicit open task propositions. The new
`stage_bridge_of_components` is conditional on its two components; it is
not a proof that either component exists.

| Check [observed] | Result | Seconds / peak GB | Log under `validator-dscan/` |
|---|---|---:|---|
| Needed cold Quote dependencies, `lake build SDscan.Split.Quote.Proof` | PASS | 1275.0 / 25.23 | `raw/resplit-quote-deps.log` |
| Quote and Inline conditional assemblies | PASS | 4.7 / 3.27 | `raw/resplit-assemblies-03.log` |
| Combined conditional/axiom audit, including needed cold Line dependencies | PASS | 766.8 / 5.08 | `raw/resplit-audit-01.log` |

[observed] Initial small-module checking found reserved identifier names,
a decidability unfolding and the distinction between `Runtime` indexed by
`before 2` versus Quote's intention view. The adapters were repaired;
the frozen semantic interface needed no change. Failed development checks
are retained in `raw/resplit-assemblies-01.log` and `-02.log`. The final
successful check contains no error placeholder or nonstandard axiom.

[observed] Inline's partial corpus was read but not rebuilt. Its conditional
consumer needs Helper, shape and the frozen bridge statements, so no cold
Inline origin/replay certificate build was necessary. Quote and Line were
built only through the modules needed by these consumers, without their full
audit/proof umbrellas. All Lean commands ran inside `validator-dscan/`,
serially, with the supplied guard and one job/thread. The 32 GB guard was
unchanged; no memory stop occurred. Cached upstream modules were replayed.

[observed] Exact successful Lean commands, from `validator-dscan/`:

```sh
LAKE_JOBS=1 LEAN_NUM_THREADS=1 python3 ~/projects/laser-lanes/_orch/lean-guard.py raw/resplit-quote-deps.log lake build SDscan.Split.Quote.Proof
LAKE_JOBS=1 LEAN_NUM_THREADS=1 python3 ~/projects/laser-lanes/_orch/lean-guard.py raw/resplit-assemblies-03.log lake build SDscan.Split.Bridge.QuoteAssembly SDscan.Split.Bridge.InlineAssembly
LAKE_JOBS=1 LEAN_NUM_THREADS=1 python3 ~/projects/laser-lanes/_orch/lean-guard.py raw/resplit-audit-01.log lake build SDscan.Split.Bridge.Audit
```

[observed] The frozen statement file's SHA-256 is
`e01d9498d1210125e653597cc53174b46b7499db332af2f5b30409d9bae0ef16`.
The unchanged `Rows.lean` and `Assembly.lean` hashes are respectively
`8b6f6707c5cb7f0e61019862733197f966cb9407b51af099e8d28cc5f75dce9a` and
`8e37017311f88c980d4ed9233b118ad53a4b5cf92722331f3d99e7c3e37f9189`.

[observed] Repository checking uses a scoped variant of `SPLIT.md`'s
isolated-index method. The initial exported-variable probe reported success,
but the caps regression fixtures inherited and overwrote the isolated index,
leaving later tracked-issue checking incomplete. The final run scopes the
override to Git calls whose actual working directory is this worktree;
fixture repositories use their own indexes. The temporary shim is outside
the repository and introduces no maintained script. Exact setup and command,
from the repository root:

```sh
task_git_dir=$(mktemp -d /private/tmp/sc-dscan-resplit-git.XXXXXX)
cat > "$task_git_dir/git" <<'SH'
#!/bin/sh
if [ "$(pwd -P)" = "/Users/ccheever/projects/laser-lanes/sc-dscan-resplit" ]; then
  GIT_INDEX_FILE="/Users/ccheever/projects/laser-lanes/sc-dscan-resplit/validator-dscan/raw/resplit-check-index" \
  GIT_OBJECT_DIRECTORY="/Users/ccheever/projects/laser-lanes/sc-dscan-resplit/validator-dscan/raw/resplit-check-objects" \
  GIT_ALTERNATE_OBJECT_DIRECTORIES=/Users/ccheever/projects/laser/.git/objects \
  exec /usr/bin/git "$@"
else
  exec /usr/bin/git "$@"
fi
SH
chmod +x "$task_git_dir/git"
(
  export GIT_INDEX_FILE="$PWD/validator-dscan/raw/resplit-check-index"
  export GIT_OBJECT_DIRECTORY="$PWD/validator-dscan/raw/resplit-check-objects"
  export GIT_ALTERNATE_OBJECT_DIRECTORIES=/Users/ccheever/projects/laser/.git/objects
  mkdir -p "$GIT_OBJECT_DIRECTORY"
  git read-tree HEAD
  git add -- validator-dscan/RESPLIT.md validator-dscan/SDscan/Split/Bridge
  git diff --cached --check
)
env -u GIT_INDEX_FILE -u GIT_OBJECT_DIRECTORY -u GIT_ALTERNATE_OBJECT_DIRECTORIES PATH="$task_git_dir:$PATH" npm run check
PATH="$task_git_dir:$PATH" git diff --check
PATH="$task_git_dir:$PATH" git diff --cached --check
```

[observed] The scoped `npm run check` **passes**: 22/22 caps regressions,
issue formatting passed, 130 LLP documents / 9,093 references, zero errors
and zero unchecked. `git diff --check` and isolated
`git diff --cached --check` pass. The complete isolated index survives the
fixture tests and contains exactly the eight intended additions relative
to HEAD. The real index's SHA-256 is unchanged. Final gate output is in
`raw/resplit-npm-check.log`; the initial inherited-index probe is retained in
`raw/resplit-npm-inherited-index.log`.

[observed] The real Git index is not used for staging.
Only eight new deliverable files are introduced: this report and seven Lean
files under `Bridge/`. No existing source, row statement, assembly or image
data is edited. No worktree commit, stash, agent, clone, network access or remote
command was used.
