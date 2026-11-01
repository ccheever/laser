# Dscan block layout: frozen relation and internal slices

[observed] Design/freeze lane `sc-layoutpf2`, Studio B, 2026-11-01.
Review-fix lane `sc-layoutpf2-fix` started with `date -u` at
**15:58:03 UTC**; its two-hour stop is **17:58:03 UTC**, before 18:00 UTC.
This delivers revised statements, falsity probes and a checked conditional
assembly. **No universal slice or laid-out-image refinement is proved here.**
[observed] Added later by the orchestrating agent: one slice, P-store
(`IndirectSlice true`), was proved afterwards in commit 66148d2c
(`Layout/Dscan/PStore/Proof.lean`). The laid-out image's refinement is still unproved.
The target is now **v2**, payload SHA-256
`90dbcda6de4ebf31b495964b1a0d35b2648b004b6da03bbf8305309ed2c3783b`,
in `showcase/lexer/arm-d/image/dscan-layout-unproved/`; v1 remains under `v1/`.

## Route decision and evidence

[inferred] Choose **route 3, a hybrid with image-specific memory policy**:
reuse dscan's stronger access/stage proof objects to obtain old-run byte
footprints, and reuse the pilot's instruction, link, pool and coordinate laws
to replay a checked layout. Do not finish the fully generic checker-to-Transfer
route for this assignment. The earlier **12–24 lane-hour forecast is withdrawn**.
[inferred] The current total is **19.5–37.5 lane-hours** (see the table), plus
G's kernel-check contingency. The orchestrating agent added the P-read and
P-store prices after a one-hour spike; P-store itself is proved in commit
66148d2c (`Layout/Dscan/PStore/`). Opus's first-round **25–45 lane-hours** was
an external review estimate made before that spike.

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
| 3, chosen hybrid | Old proof objects supply byte policy; checked words/map supply relocation; one relation and finite old-run induction supply composition. | Non-P subtotal plus the orchestrator's P-read/P-store prices, below. |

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
holes stay fetchable in the code bitmap, as in the proved image, and are
excluded only because they do not decode. It assumes no unreachable PCs.

[inferred] Existing lemmas requiring the pilot's entire `Layout.check`
cannot simply be passed this new acceptance theorem. Extract the shared
partition facts and the checked *nonopaque* block before applying local laws.
An actual old decoded step rules out the opaque alternative. One explicit **B / `AdapterSlice`** owns this extraction for D, R, C and L.
`Slices.adapters` supplies the same statement to all four `StepSlice`s in
`Assembly.advance_of_slices`. Its `BlockFacts` includes positivity/extents,
nonopacity, the local `block` acceptance, body successor relocation, decoded
terminator, unchanged fallthrough, complement, deletion, and inserted-jump
continuation facts. Both old/new concrete coordinates and the decoded old
word are returned. No caller needs the pilot's false full-image `Layout.check`. The checker accepts no
semantic policy, typing annotation, proof object or claimed reachability.

[inferred] Pilot lemmas returning `PCRel` must expose their concrete bounded
code witness before constructing `CodeRel`. Old fetch validity supplies a
canonical old offset; it cannot repair an arbitrary pilot `PCRel` witness
whose target PC is already wrong. `CodeRel.toPCRel` is deliberately one-way.

[observed] `IdentityMap.candidate` uses the actual 6,105 dscan words and
940 old ranges from the v2 map, with identity coordinates and unchanged edits.
Its `check` evaluates to **true**. `EntryChecks.entry`/`pairing` kernel-check
one canonical Vacuity caller and its full policy. `TraceSound.oldRun`,
`typing` and `actual_related_zero` exhibit a concrete completed execution,
exact history typing and `Related 0` for that pairing. Identity acceptance
is **evaluation evidence**, not a kernel acceptance theorem: two monolithic
attempts did not finish reduction under `-M 30000` (31.47 GB peak). A small sparse identity fixture
is kernel accepted. G still owes the target's literal kernel
`InstanceStatement` and byte-binding audit; no target refinement follows
from evaluation or these identity witnesses.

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
5. Actual old/new image placement. At a nonterminal cut, local **`CodeRel`** maps
   concrete PCs at arbitrary bases with witness `o < 4*oldCodeWords`.
   `CodeRel.functional_checked` proves uniqueness for every accepted candidate.
   `OldExecution.code_offset` derives an aligned bounded offset directly from
   old `FetchedPCsValid` at every actual interior cut. At the completed cut, the target PC is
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
| M | `MetadataSlice`: `check c → Compatible c.artifact lexerS3`; coverage is derived by the checked assembly. | `SDscan.static`, pilot partition/suffix facts, `Layout.artifact`, `universal_coverage`. Include opaque blocks and pool alignment. | 1–2 |
| A | `EntrySlice`: every `Entry c` has a `Pairing e` with the **fixed** policy and initial equalities. | `SClean.Fresh.interval`, `ReferenceEntry`, `ReferenceContract`, `InitialGhost`, `overlay_placed`, canonical pool bytes. Generalize the existing image-specialized clients in new files. | 2–3 |
| S | `SourceSlice`: transport `entryStart` and `SourceResult` from the paired old entry to the supplied new entry, retaining the **same observation**. | `SClean.IRRelation`, `IREnvironment.Facts`, `IRReplay.returned`, `IRObservation`; `IRComplete.transport` is the specialized integration example. Preserve source access and immutable safety. | 1–2 |
| T | `TypingSlice`: every completed admitted old dscan run has `Typing run`, including the terminal observable tags. | PC-indexed static environment and checked predecessors of words 2338–2340; history-dependent environment at the dead-x1 join. Route below. The actual empty trace passes the exact classifier. | 2–4 |
| P-frame | `AccessSlice true`: `AccessAt` on actual direct `[x6+offset]` prefixes, including saves and ready restores. | `FrameSpec`/`FramePlacement` byte intervals, `private_entry_uninitialized`, `restore_ready_from_safety`, dscan link/frame forms. | 1–2 |
| P-read | `IndirectSlice false`: `AccessAt` on all other non-store prefixes, including indexed/pool loads and no-access instructions. | `Baseline.shaped_domain`, `FrameScope` read classification, `Probes.classified_avoids_links`, actual stage relations and native macro descriptor/range facts. Instrument through **final Line/image 4**, not just StageReplay 3. | 2–4 |
| P-store | `IndirectSlice true`: `AccessAt` for every non-direct store, including full-byte exclusion of links and both pools. | Generalized good-slot store scope/P, `FrameScope.Classified`, existing Quote/Line ordinary and macro paths; shared fixed-region contracts exclude both image placements. | **Proved**: `Layout/Dscan/PStore/Proof.lean`; 0.5–1 to trim the copied adapters |
| N | `InitialSlice`: `Related run typing 0 oldInitial newInitial`. | `live_entry`, uninitialized saved slots, pairing entry equalities/ghosts/pool bytes, mapped entry, actual placements. | 0.5–1 |
| B | `AdapterSlice`: shared nonopaque block, old/new coordinates, local terminator/successor/inserted-jump facts from `check`, `CodeRel`, placement and decode. | `partitions_facts`, `chain_covers/unique`, local `block` rules, `relocate_word` proof pattern; exclude opaque words using the actual fetch. Do not reuse a lemma requiring full `Layout.check`. | 1.5–3 |
| D | `StepSlice .data`: replay every other decoded instruction, restore the relation and supply the complete safe segment. | `pure_sound`, `live_rule_sound`, indexed data/pool laws, ghost rules, placement/store framing, old prefix DataSafe. Include Q loads and all vectors. **Consume B** for the containing block and inserted ordinary terminators. | 2–3 |
| R | `StepSlice .address`: ADR/literal transport with actual pool coordinates and bounded bytes. | `instruction_adr`, `dataTarget_guard/window`, `adr_sound`, `literal_load_sound`; translate the suffix-origin law to the named pool origin. **Consume B**, including inserted ADR/literal terminators. | 0.5–1.5 |
| C | `StepSlice .flow`: B/conditions, complements, deleted jumps and inserted fallthrough jumps, with every administrative prefix safe/in-code. | `PCRelation`, `CheckedConditions`, `DeletedStep`, `InsertedStep`, `Paths`, partitions. Consume B's shared extraction and local checked control laws. | 1.5–3 |
| L | `StepSlice .link`: BL/RET, live LR slots, internal resume trampolines and final external return. | `call_link`, `Resume`, `call_guard_checked`, `call_continuation`, `resume_checked`, `trampoline_step`, live save/restore rules. **Consume B**, including inserted BL continuations. A RET may emit **RET; B**. | 2–4 |
| E | `EndpointSlice`: at `Related oldFuel oldFinal target`, target observes `run.observation` and satisfies full `ABIFrame` from the original target snapshot. | `SPromote.Observation.checked`, kept token/refusal bytes **and ghosts**, `Typing.terminal`, full vector/SP relation, old completion's ABI/link restoration. | 0.5–1 |
| G | Prove the sibling literal `InstanceStatement`, instantiate the slice bundle, audit exact words and the canonical headline. | This checked assembly; staged finite checker reductions and byte-binding audit. [observed] Three whole-image `decide +kernel` reductions have run out of memory at about 31.5 GB: two attempts at `check` on the identity candidate, and the P-store census. The staged reductions do not exist yet. Route: per-block `Layout.block` checks plus the partition chain, with chunk getters as in SPIKE-PSTORE.md. | 1–2, **contingency +2–6** |
| F | Further refreeze/review after policy-spike integration. | Recheck changed signatures, assembly, falsifiers and frozen hashes. This completed fix round is elapsed work, excluded from remaining hours. | 0.5–1 |
| **Non-P subtotal** | **14 Slices fields, including the shared adapter; G and F are separate.** | Sum of all numeric rows. | **17–32.5** |
| **Total** | Non-P subtotal, P-read 2–4 and P-store 0.5–1. | Exact arithmetic; no hidden unpriced adapter/refreeze. | **19.5–37.5** |

[inferred] A/M/S/T and policy adaptation can be developed independently.
N uses A's fixed entry fields as **arguments**, not A's proof. D/R/C/L take
the same `AdapterSlice` and the whole `AccessPolicy` explicitly, so they can be proved against its frozen
statement before either policy proof lands. E depends on the terminal
relation, not on a replay proof. Assembly already performs total dispatch
over frame/other-read/other-store and data/address/flow/link, the finite-run
induction, source/machine observation join, completion monitors, coverage and
completion uniqueness. G waits for every slice and the actual literal map.
No lane should add an extra global execution premise to `Slices`.

## Falsity review

[observed] The probe modules are [`Probes.lean`](Layout/Dscan/Probes.lean),
[`RelationChecks.lean`](Layout/Dscan/RelationChecks.lean) and
[`TraceChecks.lean`](Layout/Dscan/TraceChecks.lean),
[`EntryChecks.lean`](Layout/Dscan/EntryChecks.lean),
[`TraceSound.lean`](Layout/Dscan/TraceSound.lean),
[`AccessChecks.lean`](Layout/Dscan/AccessChecks.lean),
[`TypingChecks.lean`](Layout/Dscan/TypingChecks.lean), and
[`NonemptyTrace.lean`](Layout/Dscan/NonemptyTrace.lean).

| Failure mode | Probe / disposition |
|---|---|
| Modular old-PC witness determines one new PC | `pilot_pc_is_not_functional` refutes this for the unchanged pilot relation on a kernel-checked growing map. `CodeRel.functional_checked` and `related_pc_unique` close the exact revised relation for all checked maps; the oversized witness is rejected. |
| P's public byte means nonslot byte | `public_includes_link` refutes that inference; `classified_avoids_links` supplies the actual stronger local bridge. P-read must retain the stronger objects. |
| Fixed LR slots plus scalar-equal operands suffice | Pilot `alias_all_finite_checks` still accepts; the two actual normal-return runs produce x0 **12 versus 8**. `alias_saved_links_differ` checks the concrete saved payloads. The exact guard rejects the aliased ordinary load; all read bytes must be kept. |
| Any initialized saved memory is initially a related link | Initial ghosts are uninitialized; `LiveRel` asks for a link relation only when all eight bytes are ready. Initial pairing does not manufacture private-link provenance. |
| Load-only pool pointers need no bound | The pilot's `range_*` actual runs return **12 versus 8**; `AccessAt` demands full bounded pool bytes. `pool_padding_is_not_readable` excludes byte 309. The empty trace does not exercise the ADR path. |
| Link/pool numeric results may be observed | Existing `reject_link_copy`, `reject_pool_result`, `reject_pool_store`; canonical typing and terminal tags exclude these escapes. ADR values use pool offsets, not integer equality. |
| Plain PC relocation suffices for raw x30 | `raw_lr_needs_resume` checks a layout with deleted entry B and inserted post-BL B: raw links **12/8** satisfy Resume but **not CodeRel**; its bounded proof no longer disposes of oversized offsets by hand. `trampoline_actual_returns` checks old RET→12, new RET→8, then new B→16, finally normal external return with LR restored. L must normalize that pending jump. |
| Fallthrough or complements ignore flags/inserted prefixes | Existing `complemented_results` checks all 16 NZCV states; inserted fixtures check taken and untaken paths, including the pending second instruction. C must return one common safe/in-code segment. |
| Equal fuel / positive target progress at each step | Deleted ADR fixture returns with old **3** versus new **2** steps; the new run at fuel 3 fails. Inserted fixture needs **3** versus old **2** on fallthrough. Replay uses finite old progress and independent target lengths 0–2. |
| Scalar live mask implies vector ABI | `reject_vector_corruption` rejects a changed v8 copy against the exact relation; full vector equality is explicit throughout. This is a counterfactual copy, not a claimed reachable corrupted target. |
| Aligned slots exclude unaligned overlaps | `unaligned_slot_overlap_rejected` rejects a two-byte access starting one byte before a slot. Guards quantify **every** byte. |
| All old code-bitmap words decode | Actual dscan hole 4359 and the sparse accepted fixture refute this. Opaque blocks preserve every raw word and cannot furnish an actual source step. |
| Same image base/extent or equal entry memories | No-wrap probe above; pairing permits fresh code and translated pools, while explicitly preserving fixed regions and bytes. Source and machine memories are transported separately. |
| Terminal boundary is another interior origin node | `terminal_has_no_code_pc_premise` uses only the returned boundary. No local step is demanded after old completion, even if caller bytes decode. |
| Empty-entry/pairing or initial relation has no witness | `EntryChecks.pairing` is concrete; `TraceSound.oldRun`, `typing` and `actual_related_zero` are kernel witnesses on the admitted Vacuity caller. Identity checker acceptance is separately evaluated, not kernel proved. |
| Nonempty threshold and internal return never exercised | `NonemptyTrace.contract`, `artifactEntry` and `machineEntry` kernel-prove admission for ASCII `1e308` (`n=5`, capacity 11). `#eval report` reaches all six words 2335–2340 after **727 instructions**, and records matched BL **113**, RET **1251**, continuation **114**. **Reachability only** (Opus, round 2): `report` records visits, decodes and BL/RET pairing. It does not evaluate `siteCheck`/`siteAfter` or `accessCheck`/`AccessAt` on that path, and it stops before completion, so it cannot feed an `OldExecution`. The ADR pool tag, the indexed pool guard at 2338 and the history environment at the 2340 join remain untested even by evaluation; T, P-read and R own them. |
| Frozen classifier/byte guards reject an actual admitted run | `actual_empty_typing` kernel-checks the exact classifier and exit tags on the existing 160-instruction image-4 trace. `actual_empty_accesses` kernel-checks old-side kept-byte/link-ready/pool demands there; `keptCheck_sound` connects the byte checker to the **exact** `KeptByte`. `AccessChecks.actual_empty_accessCheck_sound` kernel-checks `accessCheck = true → AccessAt` at every point in this trace; `accessCheck_sound_at_empty` exposes that implication at an actual reached/decoded cut, under the concrete identity policy. This is not general soundness for all pairings or traces. `ExampleStage4.completion` and `Vacuity` supply its admission and actual returning execution. [observed] Limits (Opus, round 2): `AccessPolicy oldRun typing` follows from these two facts but is not stated as a theorem. No kernel-checked tuple yet inhabits every premise of a `StepSlice`. The identity pairing uses one base and the identity map, so it exercises neither relocation nor a different base. |

[observed] The original probes did **not** test functionality of `Related.pc`;
Sol and Opus found a real falsification, repaired in review round 1 below.
The empty-input trace alone supports no negative claim over reachable states.
It does not cover nonempty native scans or the threshold ADR/indexed path;
those remain universal proof obligations. Coverage additions are stated below.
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

## T route checked against the words

[observed] `TypingChecks.threshold_words` kernel-checks old words 2335–2340:
`cmp x9,#309`; `b.hs +16`; the only `adr x1,+14760`; an indexed byte load
`[x1,x9]` into x10; `b +4`; `mov x1,#48`. ADR's PC is byte 9348 and its
result is byte 24108, exactly the threshold pool. The four finite static checks in `TypingChecks` **evaluate true** (local
forms, only ADR, critical predecessors including continuations, link writers);
only `threshold_words` is a kernel theorem. The decoder survey records
all non-BL x30 writes as `ldr x30,[x6,#slot]`; no scalar/pool producer writes it.

[inferred] T's concrete route is finite static instruction checking plus an
induction carrying the exact history environment required by `Typing.step`.
x30 is always link. x1 is pool at 2338/2339; all other live GPs are data.
The predecessors of 2338, 2339 and 2340 are respectively `{2337}`, `{2338}`
and `{2336,2339}`; no internal BL continuation adds an edge into them.
At 2340 x1 can arrive as **data or pool**, so the static obligation ignores
that dead value (`.dead`) while the actual history environment remains exact.
The mov then sets x1 to data on both paths. Do not replace `Typing.step`'s
literal `siteAfter` equality with an unproved flow coercion. The universal
induction, entry/exit proof and finite-check soundness are still priced in T.

## Review round 1

[observed] This lane acted on the Sol/Opus findings supplied in the assignment.
Grok's review was pending; no Grok review or acceptance is claimed. The Grok
row and the P prices below were added afterwards by the orchestrating agent.

| Finding | Disposition / evidence |
|---|---|
| Unbounded `Related.pc` makes the target split vacuous | Replaced only the local relation with bounded `CodeRel`. `CodeRel.functional_checked`, `OldExecution.code_offset` and `RelationChecks.related_pc_unique` cover all accepted candidates/interior cuts. `Probes.pilot_pc_is_not_functional` constructs the oversized `2^64` regression on a checked map whose code grows by one word; `oversized_code_offset_rejected` excludes its wrong target. The pilot's `PCRel` is unchanged. |
| D/R/L also need control adapters | Added one named `Slices.adapters : AdapterSlice`, passed by assembly to **D/R/C/L**. B returns nonopaque block membership, both coordinates, decoded old word and `BlockFacts`. B has its own price and no global execution premise. |
| Relation probes missed actual risks | Added the functional regression, concrete identity pairing/completed run/typing/initial relation, kernel empty-trace checker-to-AccessAt implication, and admitted nonempty threshold/internal-return evaluation. Coverage and proof/evaluation limits are stated above; no blanket reachable-state negative claim remains. |
| 12–24 h underprices work, T lacks a route, adapters/refreeze omitted | Withdrew that forecast, priced B and F, supplied T's PC/predecessor route and an additive non-P subtotal. P-read/P-store descriptions are retained; their prices are reserved for the orchestrator's sibling spike. FrameScope through stages 1–4/native interiors remains open. [observed] Later, the orchestrating agent priced P-read at 2–4 h and recorded P-store as proved (0.5–1 h to trim); the total is 19.5–37.5. |
| Grok, received after the lane: (1) the same unbounded `Related.pc`; (2) P-read/P-store dominate the price; (3) D and R must emit an inserted `B` after a store or ADR terminator; (4) the probes miss the 2^64 witness and words 2335–2340; (5) Low: SPLIT says holes are not executable, but the bitmap keeps them fetchable | (1) fixed by `CodeRel` above; Grok also asked for `n < 4*newCodeWords`, which `CodeRel.functional_checked` makes unnecessary. (2) [observed] A one-hour spike proved all of P-store (`IndirectSlice true`) in **0.25 lane-hours** by reusing dscan's stage-3 store scope plus an instrumented final Line replay; see [SPIKE-PSTORE.md](SPIKE-PSTORE.md). It builds against these refrozen statements with standard axioms only. [inferred] P-read is priced at 2–4 h from the spike's rate and the 136 read sites. (3) B's `inserted` field, consumed by D and R. (4) the regression probes and the nonempty trace above. (5) the wording in "Exact checker and headline" is corrected. |

## Review round 2

[observed] All three families re-reviewed commit 234f7dd6 (on main as 2d49b1ef) blind, after
the fix round: Sol, Grok and Opus in the Claude seat.
- Sol: "land the freeze", 0.92; no findings.
- Grok: "land the freeze", 0.81.
- Opus: "land the freeze", 0.75.

All three confirm:
- `CodeRel` closes the PC defect, and no other relation in `Related` shares it;
- `AdapterSlice` is true as frozen;
- the assembly consumes every field and adds no assumptions;
- `PStore.proof` proves exactly the frozen `IndirectSlice true`.

| Finding | Disposition |
|---|---|
| Grok, and Opus 3: this file's opening, route paragraph, round-1 row and handoff contradict the priced table | Each passage now matches the table, with the orchestrating agent's additions attributed. |
| Opus 1: G and T have no working kernel route; three whole-image kernel reductions ran out of memory at about 31.5 GB | G's row now names the staged route and a 2–6 h contingency. The lanes for T and G are told to convert evaluations into chunked kernel checks. |
| Opus 2: the nonempty trace tests reachability, not the relation | The falsity table now says "reachability only" and names what remains untested and which slices own it. |
| Opus 4 (Low): `BlockFacts` leaves body-word facts and the `Resume` block to the lanes | Accepted without a refreeze. B may export a per-block form and body facts outside the bundle. L derives the `Resume` block itself. |
| Opus 5 (Low): non-vacuity is not closed as a theorem | The limits are stated in the falsity table. |

[observed] No statement file changed in round 2; the frozen hashes above stand.

## Verification of review round 1

[observed] `llp-orient` and `style` were read. Foundation is empty and the
root/current LLPs remain Draft. Governing constraints are
[LLP 0002.003 §3.1](../llp/0002.003-validated-native-backend.rfc.md#31-the-theorem-and-its-trusted-base)
and [§3.3](../llp/0002.003-validated-native-backend.rfc.md#33-the-proved-boundary-and-the-timed-boundary),
with the implemented dscan evidence in
[LLP 0002.003.001 §7.14](../llp/0002.003.001-s4-search-record.research.md#714-the-direct-scan-image-proved).
Only `validator-layout/` is changed. No commit, agent, stash, clone, network
access or remote command is part of this round.

[observed] The final driver `python3 raw/Fix1FinalBuild.py`, run inside
`validator-layout/`, removes only that package's compiled `Layout/Dscan/`
outputs, then issues the following exact compiler argument vectors serially.
Each command runs under the required wrapper, with one Lean process at a time:

```sh
for module in Checker Relation Slices Assembly Probes RelationChecks IdentityMap EntryChecks TraceChecks TraceSound AccessChecks TypingChecks NonemptyTrace Audit
do
  LAKE_JOBS=1 LEAN_NUM_THREADS=1 python3 ~/projects/laser-lanes/_orch/lean-guard.py \
    "raw/fix1-final-$module.log" lake env lean -M 30000 -j 1 \
    -o ".lake/build/lib/lean/Layout/Dscan/$module.olean" "Layout/Dscan/$module.lean"
done
LAKE_JOBS=1 LEAN_NUM_THREADS=1 python3 ~/projects/laser-lanes/_orch/lean-guard.py \
  raw/fix1-target-acceptance.log lake env lean -M 30000 -j 1 raw/Fix1TargetAcceptance.lean
```

[observed] The target acceptance file is an ignored literal transcription of
the **normative** words/map fields from v2 and v1. Python independently
checked their little-endian payload SHA-256s against each map's `newSha256`.
Its results are **v2 true / v1 false**, by evaluation, with both v2 filler
blocks 927/932 `unchanged`. No kernel instance theorem is claimed.

[observed] Assembly's exact axiom inventory is:

| Declarations | Axioms |
|---|---|
| `accessPolicy_of_slices`, `advance_of_slices`, `replay` | `propext`, `Quot.sound` |
| `old_execution`, `headline_of_slices`, `lexer_layout_refines_of_instance` | `propext`, `Classical.choice`, `Quot.sound` |

[observed] The clean serial build passes **14/14 modules** in **114.76 s**
combined; peak reported process RSS is **16.81 GB**. There are **61 distinct
axiom reports**, all using only the standard axioms above, **two non-blocking style suggestions in Probes**
and **zero errors**. The largest source file is **268 lines**;
all changes are inside `validator-layout/`. `raw/fix1-final-validation.json`
records the inventory. The raw command/PID/status/time record is
`raw/fix1-final-build.json`; deleted local outputs are listed in
`raw/fix1-final-cleaned.json`.

[observed] Frozen source SHA-256 values (four headline/statement modules first):


- `Checker.lean`: `1c6911e69fadcfa6d40c54d3e1c2d3ac665be6bd4d4cc91796240d9407c36f69`
- `Relation.lean`: `d6cfbc915d7def5c45d8256071675db1dab1656093eaae64489af37d3b006b0c`
- `Slices.lean`: `9ab2d43fb9e0bba2e9e85bb93bfcdd4aff63159c463190f71462d25d55087bdf`
- `Assembly.lean`: `6564e93af6c481ffcf4594af45de1c99961b9f03d9b3f78724c1ac0e80687224`
- `Probes.lean`: `618fc94a059f8061db7cc46760aad3e6d49149cd9ef18f7b9f25758df807c6cd`
- `RelationChecks.lean`: `527b3aaa9816d1ac7d27325f5900d3c6fac1b3c26979e51f254230d058ae7847`
- `IdentityMap.lean`: `6410426e37449df66e8ae019591d7a74ecac357ad8760f221bfe383e68fe92fe`
- `EntryChecks.lean`: `21011e9813c13626e23159ab930818792a8fabc5874bdb4eb9faa5286b126b45`
- `TraceChecks.lean`: `cd2f07f6ee28b97f6c65883be8cb66a973d9ef52900c912365b7dbf0ae7e912b`
- `TraceSound.lean`: `ea30bc175f89c7caa242fbdd0234b9decbd6485bd200921b935046c9d1041f04`
- `AccessChecks.lean`: `787bbb85b28d9af38af8306f32656f6ab96e5fdc9a119da9b3b0fd4414929d06`
- `TypingChecks.lean`: `85032a5052406404b9f1862ba267beb4d27d3bbfaf560d1db1727e00599ebd0b`
- `NonemptyTrace.lean`: `39f994307e9e10ca871b7d569f48c99ad2778af256da0749edcd240369304798`
- `Audit.lean`: `7a1365a6201ec9077f02eac9a50adb254d43e0080f4af56eabc88d9ba0e03a3c`

## Repository check and handoff

[observed] Real-index staging was attempted with exactly the changed files:

```sh
git add -- \
  validator-layout/Layout/Dscan/AccessChecks.lean \
  validator-layout/Layout/Dscan/Assembly.lean \
  validator-layout/Layout/Dscan/Audit.lean \
  validator-layout/Layout/Dscan/EntryChecks.lean \
  validator-layout/Layout/Dscan/IdentityMap.lean \
  validator-layout/Layout/Dscan/NonemptyTrace.lean \
  validator-layout/Layout/Dscan/Probes.lean \
  validator-layout/Layout/Dscan/Relation.lean \
  validator-layout/Layout/Dscan/RelationChecks.lean \
  validator-layout/Layout/Dscan/Slices.lean \
  validator-layout/Layout/Dscan/TraceSound.lean \
  validator-layout/Layout/Dscan/TypingChecks.lean \
  validator-layout/SPLIT.md
```

[observed] It exited **128**: the sandbox denied creation of
`/Users/ccheever/projects/laser/.git/worktrees/sc-layoutpf2/index.lock`
(`Operation not permitted`). Real staging is therefore **not complete**.
No commit was made. The orchestrator must stage these 13 files in its writable
Git environment; the working tree retains the modified/new deliverables.

[observed] As in the original freeze, checking uses a root-scoped isolated
index under ignored `raw/`. `raw/fix1-check-setup.json` records the same
13-file `git add` argument list and the exact `GIT_INDEX_FILE`,
`GIT_OBJECT_DIRECTORY`, and `GIT_ALTERNATE_OBJECT_DIRECTORIES` values.
`raw/fix1-check-bin/git` applies those values **only** when Git runs at this
repository root; caps fixture repositories use their own indexes. The real
index's SHA-256 is recorded in `raw/fix1-real-index-before.sha256` and checked
again after validation. The isolated cached diff contains only these 13 files.

[observed] The first isolated-index `npm run check` passed in **10.90 s**:
all budget checks, **22/22 caps regressions**, issue formatting, and
**132 LLP documents / 10,586 references / zero errors / zero unchecked**.
Evidence: `raw/fix1-npm-check.log`. The final report is re-staged in the
isolated index and checked with these exact repository-root commands:

```sh
PATH="$PWD/validator-layout/raw/fix1-check-bin:$PATH" git add -- validator-layout/SPLIT.md
PATH="$PWD/validator-layout/raw/fix1-check-bin:$PATH" git diff --cached --check
env -u GIT_INDEX_FILE -u GIT_OBJECT_DIRECTORY -u GIT_ALTERNATE_OBJECT_DIRECTORIES \
  PATH="$PWD/validator-layout/raw/fix1-check-bin:$PATH" npm run check \
  > validator-layout/raw/fix1-npm-final.log 2>&1
git diff --check
```

[observed] The headline and checker acceptance predicate are unchanged.
At the end of this fix round, all 14 universal slice fields, including B's
shared adapter, were open, and the headline theorem was still conditional.
The concrete witnesses and trace probes discharge no universal P-read or
P-store obligation. When this round ended, Grok's review had not been received.

[observed] Added afterwards by the orchestrating agent:
- Commit 66148d2c proves P-store (`Slices.indirectStores`), so **13 fields
  remain open**.
- The P prices and total are in the table. Grok's review is in the round-1
  table, and round 2 is below.
