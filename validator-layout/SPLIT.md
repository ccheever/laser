# Dscan block layout: frozen relation and internal slices

[observed] Design/freeze lane `sc-layoutpf2`, Studio B, 2026-11-01.
The first `date -u` was **14:52:32 UTC**; the deadline is 18:55 UTC.
This delivers statements, falsity probes and a checked conditional assembly.
**No universal slice or laid-out-image refinement is proved here.** The
sibling's words were unavailable and no instance bytes are invented.

## Route decision and evidence

[inferred] Choose **route 3, a hybrid with image-specific memory policy**:
reuse dscan's stronger access/stage proof objects to obtain old-run byte
footprints, and reuse the pilot's instruction, link, pool and coordinate laws
to replay a checked layout. Do not finish the fully generic checker-to-Transfer
route for this assignment. Estimated remaining work is **12–24 lane-hours**,
including literal-instance checking/integration, excluding this freeze.
This is a forecast, not a cap or a measured saving.

[observed] The evidence is more precise than “P proves memory safety”:

- [`Bridge/Slices.lean`](../validator-dscan/SDscan/Split/Bridge/Slices.lean)
  defines P's `Footprint`. Its public-read domain excludes changed image
  bytes, but **includes private link slots**. The kernel theorem
  `Probes.public_includes_link` checks this for every admitted shape Run
  and every saved-link offset. P's exported footprint alone cannot close
  layout's alias obligation.
- The stronger underlying
  [`HelperIdent.FrameScope`](../validator-dscan/SDscan/Split/HelperIdent/FrameScope.lean)
  classifies **reads and writes**, including indirect borrowed-home accesses.
  `HelperIdent.ShapeScope.shaped` retains that path on the actual shape run.
  `Probes.link_slots_good` kernel-checks that the actual link offsets are
  disjoint from the borrowed homes. `Probes.classified_avoids_links` applies
  the existing `SliceP.classified_scope` to **any classified access event**,
  obtaining exclusion of every byte of every link slot. This is a checked
  local bridge, not another assumed alias analysis.
- [`SShape.Split.Memory.Bytes.Domain`](../validator-shape/SShape/Split/Memory/Bytes.lean)
  already combines ordinary/pool membership with `OutsideLinks`.
  [`Line.Baseline.shaped_domain`](../validator-dscan/SDscan/Split/Line/BaselinePath.lean)
  exports that stronger domain on actual shape accesses with non-LR
  destinations. The dscan stage relations and local macro facts are the
  reuse path for carrying it through substitutions.
- `Assembly.old_execution` actually invokes
  `SDscan.Split.Bridge.lexer_dscan_refines` and obtains one completed old
  execution, its source run, observation, prefix safety and ABI. It does
  **not** pretend that the endpoint theorem exports a prefix policy.

[inferred] The remaining policy work is instrumentation/adaptation of
existing stage traversals, not reconstruction of all machine pointer origins
from raw words. In particular `StageReplay` only exports stages **2 and 3**;
the final image is **4**. P-read/P-store must carry the stronger policy through
the existing Line replay, including every native/recovery interior. Merely
importing the closed headline, `p_slice` or `stage_bridge` is insufficient.
No edits to dscan proof files are required: new adapters can import their local
lemmas and traverse the existing relations in this package.

| Route | Assessment [inferred] | Remaining price |
|---|---|---:|
| 1, entirely image-specific new simulation | Sound with the same link/pool/entry obligations, but duplicates pilot instruction/control laws. | No justified advantage over the hybrid. |
| 2, finish generic checker ⇒ Transfer | Must still establish arbitrary-image byte origins/ranges, joint policy and global transport. The alias/range counterexamples remain relevant. | Pilot's **12–38 h**, before any unpriced dscan mode/hole adaptation. |
| 3, chosen hybrid | Old proof objects supply byte policy; checked words/map supply relocation; one relation and finite old-run induction supply composition. | **12–24 h**, table below. |

[observed] The pilot's best rate anchor was about 0.28 h per integrated
checkpoint; dscan's re-split then closed already-built local components in
3–13 minutes each ([record §7.14](../llp/0002.003.001-s4-search-record.research.md#714-the-direct-scan-image-proved)).
[inferred] Those measurements justify reuse, but do not justify pricing
fresh entry/source/control integration as another two-hour dscan re-split.
Policy instrumentation and universal entry transport dominate uncertainty.

## Exact checker and headline

[observed] The authoritative definitions are
[`Checker.lean`](Layout/Dscan/Checker.lean),
[`Relation.lean`](Layout/Dscan/Relation.lean), and
[`Slices.lean`](Layout/Dscan/Slices.lean), in namespace `Layout.Dscan`.

```lean
structure Candidate where
  words : Array (BitVec 32)
  map : Layout.Certificate

def Headline : Prop := ∀ c : Candidate,
  check c = true → Refines lexerS3 c.image.toArtifact

def InstanceStatement (words : Array (BitVec 32)) (map : Layout.Certificate) : Prop :=
  check ⟨words,map⟩ = true

theorem headline_of_slices (slices : Slices) : Headline
theorem lexer_layout_refines_of_instance (slices : Slices)
    (words : Array (BitVec 32)) (map : Layout.Certificate)
    (instanceChecked : InstanceStatement words map) :
    Refines lexerS3 (Candidate.image ⟨words,map⟩).toArtifact
```

[observed] `Candidate.image` constructs entry, bitmap and relocated pool
metadata from the map/words, retaining dscan's allocation/frame metadata.
Its artifact projection equals `Layout.artifact oldImage.toArtifact words map`.
There is no independently trusted metadata copy. `check` fixes the old prefix
to **4,423 words**, old entry to zero, checks partition/permutation, preserved
bodies, terminators, successors, complements, BL/continuations, ADR/literals,
the complete identical suffix and declaration-specific pool alignment.
The actual pool is **309 bytes**, at old offset **24,108**; the preserved
suffix is **6,728 bytes**, including gaps and the three final padding bytes.
Neither the read domain nor the relation expands the pool to include padding.

[observed] Dscan has undecodable holes **inside** its prefix bitmap;
`Probes.actual_dscan_hole` kernel-checks word 4359 is zero and undecodable.
The pilot checker rejects such words. The new `opaqueBlock` alternative
accepts only an unchanged block whose corresponding words are equal and
**all** undecodable. `Probes.hole_not_executable` checks that an actual
machine step cannot execute such a word. This extends structural acceptance;
it does not mark holes executable or assume unreachable PCs.

[inferred] Existing lemmas requiring the pilot's entire `Layout.check`
cannot simply be passed this new acceptance theorem. Extract the shared
partition facts and the checked *nonopaque* block before applying local laws.
An actual old decoded step rules out the opaque alternative. The metadata,
flow and link slices own these small adapters. The checker accepts no
semantic policy, typing annotation, proof object or claimed reachability.

[observed] An ignored identity probe using the actual 6,105 dscan words and
4,423 one-word identity blocks evaluates this exact `check` to **true**.
This is non-vacuity evidence by evaluation, **not** a kernel acceptance
theorem. A small sparse identity fixture is kernel accepted. The future
laid-out literal instance must supply its own kernel `InstanceStatement`,
then apply the closed slice bundle; evaluation or a block-map JSON is not
that theorem. The instance also needs the ordinary byte-binding audit to the
sibling's produced image before any measured-image claim.

## One relation

[inferred] `Entry c` is exactly a canonical target input contract, machine
entry and artifact entry. `Pairing e` constructs an admitted old dscan entry
with the same fixed caller/frame regions and entry scalar/SP/flags/vectors,
equal fixed entry bytes/ghosts and corresponding constant-pool bytes/ghosts.
It permits **different old/new image bases**. It fixes the policy's kept
domain to `KeptByte`: fixed-region bytes excluding every eight-byte saved
link slot. The pool bases are the actual old/new threshold addresses and
`poolBytes = 309`; the producer cannot weaken the domain or remove slots.

[observed] A same-base pairing is unjustified for universal entries: a
smaller target can fit near `2^64` when the old image cannot. A return or
caller buffer can also occupy bytes belonging only to the larger old image.
`Probes.same_base_extent_is_not_valid` checks the elementary no-wrap
obstruction. `SClean.Fresh.interval` already proves fresh placement away
from eight finite forbidden regions, including frame, current image and
host return. Its image-specialized `ReferenceEntry`/`ReferenceContract`
clients are reuse patterns, not directly applicable layout lemmas.

[inferred] `OldExecution p` fixes **one** real old fuel/final/observation and
all its safety/ABI facts. `Typing run` retains a dynamic environment at each
old step count: ordinary data are equal, links use `Resume`, pool pointers
share an offset from their respective pools. The instruction classifier is
deterministic. LR frame reloads are always `.restore`, never scalar loads;
the register-offset rules are explicit. `Typing.step` requires accepted
operands and the actual environment update; `terminal` requires the observed
and callee-saved GPs to be data and x30 to be a link. Join points do not
require different incoming histories to have an identical dead-value type.

[inferred] **The sole old/new invariant is**
`Related run typing k oldState newState`. It carries:

1. The exact old prefix `run k oldInitial`, `k ≤ oldFuel`, and both original
   entry snapshots.
2. The pilot's typed scalar relation, equal SP/NZCV and **all 128 bits of
   every vector register**. No scalar live mask substitutes for vector ABI.
3. Kept-byte equality, related **initialized** saved links, and translated
   pool-byte equality, through `MemoryPolicy.LiveRel`.
4. Equal ghost bits on every fixed byte, plus corresponding pool ghosts.
   Saved private entry bytes need no link relation before initialization.
5. Actual old/new image placement. At a nonterminal cut, `PCRel` maps
   concrete PCs at arbitrary bases. At the completed cut, the target PC is
   the original external return, with **no interior CodePC requirement**.

[inferred] `AccessAt` supplies full-byte kept loads, stores outside link
slots and **both** pools, initialized LR reloads, and bounded translated
pool/literal reads. `AccessPolicy run typing` proves it on every actual old
prefix. This is explicitly open image-specific work. Equal scalar addresses,
old DataSafe or P's public-read projection are not substitutes.

[observed] Every local step returns `Advance`: zero, one or two actual
target instructions, a `Segment` on that very list, and the same `Related`
at `k+1`. `Segment` includes decode, safe accesses, code-PC validity and
reserved-register facts at **every interior instruction**. Its length bound
allows insertion, including a return trampoline, and deletion.

[observed] `Assembly.replay` is already checked: induction on the finite
old run appends these segments and proves `newCount ≤ 2*oldCount`. No equal
fuel, positive target step at every old step, arbitrary post-return step law,
or new decreasing-rank hypothesis is assumed. The source proof already
terminates; this theorem does not assert divergence reflection or a timing
speedup. Zero target steps therefore need no generic divergence argument.

## Internal assignments and prices

[inferred] The following prices are **remaining** lane-hours. Existing
lemmas are reuse candidates with signature adaptations; the statements below
are open, even where local constituents have already been proved. The
authoritative quantified statements are `Slices.lean`, not abbreviated
descriptions in this table.

| Slice | Frozen statement / required result | Existing material to reuse | Hours |
|---|---|---|---:|
| M | `MetadataSlice`: `check c → Compatible c.artifact lexerS3`; coverage is derived by the checked assembly. | `SDscan.static`, pilot partition/suffix facts, `Layout.artifact`, `universal_coverage`. Include opaque blocks and pool alignment. | 0.5–1 |
| A | `EntrySlice`: every `Entry c` has a `Pairing e` with the **fixed** policy and initial equalities. | `SClean.Fresh.interval`, `ReferenceEntry`, `ReferenceContract`, `InitialGhost`, `overlay_placed`, canonical pool bytes. Generalize the existing image-specialized clients in new files. | 1–2 |
| S | `SourceSlice`: transport `entryStart` and `SourceResult` from the paired old entry to the supplied new entry, retaining the **same observation**. | `SClean.IRRelation`, `IREnvironment.Facts`, `IRReplay.returned`, `IRObservation`; `IRComplete.transport` is the specialized integration example. Preserve source access and immutable safety. | 1–2 |
| T | `TypingSlice`: every completed admitted old dscan run has `Typing run`, including the terminal observable tags. | Pilot `checkRule`/`afterRule`, `checkIndexed`/`afterIndexed`, dscan's actual link and pool forms. The actual empty trace passes the exact classifier. | 0.5–1.5 |
| P-frame | `AccessSlice true`: `AccessAt` on actual direct `[x6+offset]` prefixes, including saves and ready restores. | `FrameSpec`/`FramePlacement` byte intervals, `private_entry_uninitialized`, `restore_ready_from_safety`, dscan link/frame forms. | 1–2 |
| P-read | `IndirectSlice false`: `AccessAt` on all other non-store prefixes, including indexed/pool loads and no-access instructions. | `Baseline.shaped_domain`, `FrameScope` read classification, `Probes.classified_avoids_links`, actual stage relations and native macro descriptor/range facts. Instrument through **final Line/image 4**, not just StageReplay 3. | 1–2 |
| P-store | `IndirectSlice true`: `AccessAt` for every non-direct store, including full-byte exclusion of links and both pools. | Generalized good-slot store scope/P, `FrameScope.Classified`, existing Quote/Line ordinary and macro paths; shared fixed-region contracts exclude both image placements. | 1–2 |
| N | `InitialSlice`: `Related run typing 0 oldInitial newInitial`. | `live_entry`, uninitialized saved slots, pairing entry equalities/ghosts/pool bytes, mapped entry, actual placements. | 0.5–1 |
| D | `StepSlice .data`: replay every other decoded instruction, restore the relation and supply the complete safe segment. | `pure_sound`, `live_rule_sound`, indexed data/pool laws, ghost rules, placement/store framing, old prefix DataSafe. Include Q loads and all vectors. | 1–2 |
| R | `StepSlice .address`: ADR/literal transport with actual pool coordinates and bounded bytes. | `instruction_adr`, `dataTarget_guard/window`, `adr_sound`, `literal_load_sound`; translate the suffix-origin law to the named pool origin. | 0.5–1 |
| C | `StepSlice .flow`: B/conditions, complements, deleted jumps and inserted fallthrough jumps, with every administrative prefix safe/in-code. | `PCRelation`, `CheckedConditions`, `DeletedStep`, `InsertedStep`, `Paths`, partitions. Adapt common extraction to the holes-aware checker. | 1–2 |
| L | `StepSlice .link`: BL/RET, live LR slots, internal resume trampolines and final external return. | `call_link`, `Resume`, `call_guard_checked`, `call_continuation`, `resume_checked`, `trampoline_step`, live save/restore rules. A RET may emit **RET; B**. | 1–2 |
| E | `EndpointSlice`: at `Related oldFuel oldFinal target`, target observes `run.observation` and satisfies full `ABIFrame` from the original target snapshot. | `SPromote.Observation.checked`, kept token/refusal bytes **and ghosts**, `Typing.terminal`, full vector/SP relation, old completion's ABI/link restoration. | 0.5–1 |
| G | Prove the sibling literal `InstanceStatement`, instantiate the slice bundle, audit exact words and the canonical headline. | This checked assembly; staged finite checker reductions and byte-binding audit. | 1–2 |
| **Total** | **13 slice fields and a separate final instance; no hidden global Transfer task.** | Arithmetic sum **11.5–23.5**, rounded. | **12–24** |

[inferred] A/M/S/T and policy adaptation can be developed independently.
N uses A's fixed entry fields as **arguments**, not A's proof. D/R/C/L take
the whole `AccessPolicy` explicitly, so they can be proved against its frozen
statement before either policy proof lands. E depends on the terminal
relation, not on a replay proof. Assembly already performs total dispatch
over frame/other-read/other-store and data/address/flow/link, the finite-run
induction, source/machine observation join, completion monitors, coverage and
completion uniqueness. G waits for every slice and the actual literal map.
No lane should add an extra global execution premise to `Slices`.

## Falsity review

[observed] The probe modules are [`Probes.lean`](Layout/Dscan/Probes.lean),
[`RelationChecks.lean`](Layout/Dscan/RelationChecks.lean) and
[`TraceChecks.lean`](Layout/Dscan/TraceChecks.lean).

| Failure mode | Probe / disposition |
|---|---|
| P's public byte means nonslot byte | `public_includes_link` refutes that inference; `classified_avoids_links` supplies the actual stronger local bridge. P-read must retain the stronger objects. |
| Fixed LR slots plus scalar-equal operands suffice | Pilot `alias_all_finite_checks` still accepts; the two actual normal-return runs produce x0 **12 versus 8**. `alias_saved_links_differ` checks the concrete saved payloads. The exact guard rejects the aliased ordinary load; all read bytes must be kept. |
| Any initialized saved memory is initially a related link | Initial ghosts are uninitialized; `LiveRel` asks for a link relation only when all eight bytes are ready. Initial pairing does not manufacture private-link provenance. |
| Load-only pool pointers need no bound | The pilot's `range_*` actual runs return **12 versus 8**; `AccessAt` demands full bounded pool bytes. `pool_padding_is_not_readable` excludes byte 309. The empty trace does not exercise the ADR path. |
| Link/pool numeric results may be observed | Existing `reject_link_copy`, `reject_pool_result`, `reject_pool_store`; canonical typing and terminal tags exclude these escapes. ADR values use pool offsets, not integer equality. |
| Plain PC relocation suffices for raw x30 | `raw_lr_needs_resume` checks a layout with deleted entry B and inserted post-BL B: raw links **12/8** satisfy Resume but **not PCRel**. `trampoline_actual_returns` checks old RET→12, new RET→8, then new B→16, finally normal external return with LR restored. L must normalize that pending jump. |
| Fallthrough or complements ignore flags/inserted prefixes | Existing `complemented_results` checks all 16 NZCV states; inserted fixtures check taken and untaken paths, including the pending second instruction. C must return one common safe/in-code segment. |
| Equal fuel / positive target progress at each step | Deleted ADR fixture returns with old **3** versus new **2** steps; the new run at fuel 3 fails. Inserted fixture needs **3** versus old **2** on fallthrough. Replay uses finite old progress and independent target lengths 0–2. |
| Scalar live mask implies vector ABI | `reject_vector_corruption` rejects a changed v8 copy against the exact relation; full vector equality is explicit throughout. This is a counterfactual copy, not a claimed reachable corrupted target. |
| Aligned slots exclude unaligned overlaps | `unaligned_slot_overlap_rejected` rejects a two-byte access starting one byte before a slot. Guards quantify **every** byte. |
| All old code-bitmap words decode | Actual dscan hole 4359 and the sparse accepted fixture refute this. Opaque blocks preserve every raw word and cannot furnish an actual source step. |
| Same image base/extent or equal entry memories | No-wrap probe above; pairing permits fresh code and translated pools, while explicitly preserving fixed regions and bytes. Source and machine memories are transported separately. |
| Terminal boundary is another interior origin node | `terminal_has_no_code_pc_premise` uses only the returned boundary. No local step is demanded after old completion, even if caller bytes decode. |
| Frozen classifier/byte guards reject an actual admitted run | `actual_empty_typing` kernel-checks the exact classifier and exit tags on the existing 160-instruction image-4 trace. `actual_empty_accesses` kernel-checks old-side kept-byte/link-ready/pool demands there; `keptCheck_sound` connects the byte checker to the **exact** `KeptByte`. `ExampleStage4.completion` and `Vacuity` supply its admission and actual returning execution. |

[observed] No reachable-state falsification of the frozen statements was
found. The finite empty run does not cover nonempty native scans or the
bounded threshold ADR/indexed load; those remain universal policy work.
The pilot fixtures refute proposed raw-state shortcuts, not the fully
quantified source-level Refines implication: no source refinement for those
fixtures was constructed. All failed development elaborations were repaired;
they are retained in the ignored raw logs, not represented as proved results.

## Pilot modules retained and superseded

[inferred] Keep `Certificate`, `Checker`'s local word/block rules, `Partition`,
`Artifact`, `Control`, `Paths`, `CheckedControl`, `CheckedAddress`,
`PCRelation`, `CheckedConditions`, `DeletedStep` and `InsertedStep` as
local checked-map/control libraries. Keep `RegisterRelation`, `Ordinary`,
`AddressMemory`, `AddressRules`, `MemoryRelation`, `LiveSlots`, `LiveRules`,
`IndexedRules`, `FrameGuards`, `SourceGuards`, `HomeGuards`, `ImageMemory`
and `SafetyFrames` for their local typing, byte, ghost and placement laws.
`Composition.of_completions` and its uniqueness proof are used unchanged.
`Obstructions`, `UseObstructions`, `BoundsTests`, and `Tests` remain falsifiers.

[inferred] Supersede the **whole-image** generic `check → Transfer` task for
this target with `Dscan.Slices → Dscan.Headline`; leave it explicitly open
in `PILOT.md`. Supersede only the pilot's top-level structural acceptance
with the conservative holes-aware `Dscan.check`. Do not claim old full-check
soundness lemmas apply to it automatically. The pilot's V2 use/bounds/home
certificate producers and V2 boundaries are retained historical components,
not prerequisites for dscan. Old-run image-specific policy replaces the
generic ordinary-origin solver and V2-specific range automaton here.
`Progress.Until`/rank certificates are unnecessary for this finite forward
replay, though useful for a future divergence theorem. No pilot file or
existing theorem is deleted or relabeled proved.

## Governing context and verification

[observed] Read the requested pilot, composition/obstructions, dscan
RESPLIT/SLICES, LZ4 SPLIT, and LLP 0002.003.001 §§7.4–7.6 in order.
Also read §§7.14–7.15, LAYOUT2, rules/scope fence and the `llp-orient`/`style`
skills. Foundation is empty; root/current LLPs remain Draft. Governing
constraints are [LLP 0002.003 §3.1](../llp/0002.003-validated-native-backend.rfc.md#31-the-theorem-and-its-trusted-base)
and [§3.3](../llp/0002.003-validated-native-backend.rfc.md#33-the-proved-boundary-and-the-timed-boundary).
This authorized design adds no tracker or repository gate. Hand-off: the
slice signatures and separate future literal instance; no skill maintenance.

[observed] Final verification compiles each of the eight modules separately,
in dependency order, so only one Lean child can run at a time. From
`validator-layout/`, the exact compiler commands are the following loop
(the executed Python driver issued these same argument vectors and recorded
them in `raw/layoutpf2-final-serial.json`):

```sh
for module in Checker Relation Slices Assembly Probes RelationChecks TraceChecks Audit
do
  LAKE_JOBS=1 LEAN_NUM_THREADS=1 python3 ~/projects/laser-lanes/_orch/lean-guard.py \
    "raw/layoutpf2-final-$module.log" lake env lean -M 30000 -j 1 \
    -o ".lake/build/lib/lean/Layout/Dscan/$module.olean" "Layout/Dscan/$module.lean"
done
LAKE_JOBS=1 LEAN_NUM_THREADS=1 python3 ~/projects/laser-lanes/_orch/lean-guard.py \
  raw/layoutpf2-identity.log lake env lean -M 30000 -j 1 raw/Layoutpf2Identity.lean
```

[observed] `Layoutpf2Identity.lean` imports the checker, constructs the
actual-word candidate with blocks `(Array.range 4423).map (fun j =>
⟨j,1,j,.unchanged⟩)`, identity order/positions, old/new prefix 4423 and
old/new entry zero, and evaluates `check candidate`. It is an ignored probe,
not a new maintained producer or a kernel instance theorem.

[observed] Repository checking uses RESPLIT's root-scoped isolated index,
including **all** new deliverables. The following setup and gate run from
the repository root; fixture repositories retain their own indexes:

```sh
python3 - <<'PY'
from pathlib import Path
import os, subprocess
root = Path.cwd()
raw = root / 'validator-layout/raw'
common = Path(subprocess.check_output(['git','rev-parse','--git-common-dir'], text=True).strip())
common = (root / common).resolve()
(raw / 'layoutpf2-check-bin').mkdir(exist_ok=True)
(raw / 'layoutpf2-check-objects').mkdir(exist_ok=True)
shim = raw / 'layoutpf2-check-bin/git'
shim.write_text(f'''#!/bin/sh
if [ "$(pwd -P)" = "{root}" ]; then
  GIT_INDEX_FILE="{raw}/layoutpf2-check-index" \\
  GIT_OBJECT_DIRECTORY="{raw}/layoutpf2-check-objects" \\
  GIT_ALTERNATE_OBJECT_DIRECTORIES="{common}/objects" \\
  exec /usr/bin/git "$@"
else
  exec /usr/bin/git "$@"
fi
''')
shim.chmod(0o755)
env = {**os.environ, 'GIT_INDEX_FILE':str(raw / 'layoutpf2-check-index'),
       'GIT_OBJECT_DIRECTORY':str(raw / 'layoutpf2-check-objects'),
       'GIT_ALTERNATE_OBJECT_DIRECTORIES':str(common / 'objects')}
subprocess.run(['git','read-tree','HEAD'], env=env, check=True)
subprocess.run(['git','add','--','validator-layout/.gitignore',
    'validator-layout/lakefile.toml','validator-layout/lake-manifest.json',
    'validator-layout/Layout/Dscan','validator-layout/SPLIT.md'], env=env, check=True)
subprocess.run(['git','diff','--cached','--check'], env=env, check=True)
PY
env -u GIT_INDEX_FILE -u GIT_OBJECT_DIRECTORY -u GIT_ALTERNATE_OBJECT_DIRECTORIES \
  PATH="$PWD/validator-layout/raw/layoutpf2-check-bin:$PATH" npm run check \
  > validator-layout/raw/layoutpf2-npm-final.log 2>&1
git diff --check
PATH="$PWD/validator-layout/raw/layoutpf2-check-bin:$PATH" git diff --cached --check
```

| Check [observed] | Result | Evidence |
|---|---|---|
| Eight final direct serial compiler invocations | **8/8 PASS**, 26.92 s combined; peak **6.03 GB** | `raw/layoutpf2-final-*.log`, `raw/layoutpf2-final-serial.json` |
| Conditional assembly / future instance adapter | **PASS**, only `propext`, `Classical.choice`, `Quot.sound` | `raw/layoutpf2-final-Assembly.log`, `raw/layoutpf2-final-Audit.log` |
| New/explicitly printed axiom inventory | **44 reports**, including **30 distinct new theorems**; standard axioms only | `raw/layoutpf2-final-validation.json` |
| Actual admitted empty-run classifier and byte guards | **PASS in kernel** | `raw/layoutpf2-final-TraceChecks.log`; 11.2 s / 6.03 GB |
| Pilot alias/range, link trampoline, extent, holes, vector/ghost/byte probes | **PASS in kernel** | `raw/layoutpf2-final-Probes.log`, `raw/layoutpf2-final-RelationChecks.log` |
| Actual dscan identity structural acceptance | **true by evaluation**, 9.2 s / 2.91 GB; no kernel-instance claim | `raw/layoutpf2-identity.log` |
| Isolated-index `npm run check` | **PASS**, 22/22 caps regressions, issue formatting, 132 LLP documents; zero reference errors/unchecked | `raw/layoutpf2-npm-final.log` |
| Source/link/scope/whitespace/index checks | **PASS**; 8 Lean files, largest 201 lines, no proof shortcut/postulate declarations; protected tracked packages unchanged; real index hash unchanged | `raw/layoutpf2-final-validation.json`, Git commands above |

[observed] The package's only existing-file edits add its local dscan path
dependency/manifest entries, include the freeze audit in its own default
targets, and ignore local raw outputs. Eight Lean files and this design note
are new. No existing proof/package source outside `validator-layout/` changed.
No slice implementation, commit, real-index staging, stash, agent, clone,
network access, remote command or performance measurement was performed.

[observed] Core frozen SHA-256 values:

- `Checker.lean`: `1c6911e69fadcfa6d40c54d3e1c2d3ac665be6bd4d4cc91796240d9407c36f69`
- `Relation.lean`: `db0bf0793dddc7c9d4cd4b376cc404186bd091c9e8a35fe3563fca15063b6bad`
- `Slices.lean`: `65b7a3ca87bcff6fa7d29ff21c492e58e3f3a7fa25775ec51e5db7093e53ddd8`
- `Assembly.lean`: `cd73f023ea96e5223136d37b63596ed9cdef32cc93ec38e8a1e0c4589851271e`
