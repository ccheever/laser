# Layout proof pilot — both sessions

**Status:** Partial; generic checker-to-Transfer theorem open
**Author:** Codex, lane sc-layoutpf
**Date:** 2026-10-27 UTC

[observed] Session 2 exercised the core. The package now proves checker-derived
partition/permutation/coordinate facts, ordinary pure instruction laws,
guarded finite address-use rules, live saved-slot rules using the existing
initialization ghost, a finite pool-bound/address invariant, concrete control
laws and a ranked finite-run lift. **`check old new cert = true → Transfer ...`
is not proved.** No new V2 or route-(b) refinement is claimed.

[inferred] **Revised remaining price: 12–38 lane-hours for the generic layer
plus a route-(b) instance; approximately 15–41 hours including this three-hour
pilot box.** This uses both sessions' measurements, especially the 16–17-minute
integrated core checkpoints. It is a conditional forecast, not a completion
measurement, reliable cap, or budget authorization. Ordinary memory origins
and global transport remain the main uncertainties.

## Scope and exact endpoint

[observed] Read CLAUDE.md, rules/RULES.md, rules/NOT-DOING.md, LLP 0000,
foundation/current links, and the llp-orient/style skills. Foundation is empty.
Governing references are
[LLP 0002.003 §3.1](../llp/0002.003-validated-native-backend.rfc.md#31-the-theorem-and-its-trusted-base),
[§3.3](../llp/0002.003-validated-native-backend.rfc.md#33-the-proved-boundary-and-the-timed-boundary),
[§3.4](../llp/0002.003-validated-native-backend.rfc.md#34-producers),
[§11.8](../llp/0002.003-validated-native-backend.rfc.md#118-s4-the-route),
and decision 22 in
[LLP 0002.003.001 §7.5](../llp/0002.003.001-s4-search-record.research.md#75-layout-on-the-priced-route-and-on-v2).

[inferred] The brief’s decisions are orchestrator instructions, not statements
confirmed by ccheever. No production architecture was selected or ratified.

[observed] The exact existing Refines boundary is preserved:

```lean
Layout.Composition.refines_of_transfer
  (p : Program) (old new : Artifact)
  (proved : Refines p old) (transfer : Transfer p old new) : Refines p new
```

[observed] `Transfer` requires new metadata compatibility/coverage and a pairing
for every new entry. Each `EntryPair` supplies a valid old entry, source
execution/observation/safety transport, and complete machine execution with
every safety/ABI conjunct. `Layout.v2_refines_of_transfer` applies this to
`S4V2R.V2.lexer_shape_recipe_refines`, **with Transfer still a premise**.

[inferred] Complete-execution pairing fits the existing independent fuels.
Equal raw initial memories, image extents, pool placements, snapshots or fuel
would omit real obligations. This interface exposes those obligations.

## What is checked on V2

[observed] The actual retained all-function V2 layout accepts: **1,072 blocks,
8,246 → 8,115 code words**, 155 deleted jumps, 24 inserted jumps, 126
complemented conditions, 767 unchanged terminators, and **312 unchanged suffix
bytes**, including padding. Sources: retained objects/block map/assembly under
`showcase/lexer/arm-d/experiments/raw/layout2/`; construction commands are in
[LAYOUT2.md](../showcase/lexer/arm-d/experiments/LAYOUT2.md#construction-and-checks-before-timing).

[observed] `Layout.check` checks word decoding, all bodies/terminators,
fallthrough, leader targets, complements, inserted/deleted jumps, BL and
continuations, ADR/literal suffix targets and identical suffix words. AL/NV
complements, unsupported indirect branches, ADRP and ADR into code are rejected.
`checkArtifact` also checks the constructed entry/bitmap/pool metadata;
declaration-specific pool alignment remains open.

[observed] `Layout.V2Check.old_words_bound` kernel-binds old words to the
existing V2 words. Session 1 reassembled and compared complete layout text.

| Image | Bytes | Complete text SHA-256 |
|---|---:|---|
| Old V2 | 33,296 | `f2821ad4d1a0ba8bc2c304db3b90a34c610c00fdf5e5c9f6ee9ae92b56d7c7cf` |
| Layout V2 | 32,772 | `50c82079ad947d85574d3f3f1d641c6a35517bb488b64019ef0df24ba87c0f59` |

[observed] The finite use certificate has 8,246 row indices sharing 15
templates/four environments. It checks actual paired decoded instructions,
operand types, all successor flows, return masks and x6 preservation. Types
are data/link/pool/dead. V2 has 29 calls, 18 x30 fixed-slot save/restore pairs,
18 returns, one ADR, one pool ADD and one pool byte load. Eleven finite phases
check the pool guard/address calculation; a rank certificate checks deleted
jumps. A separate x30-link check accepts every row.

[observed] The final generated evaluation prints:

```text
(true, true)   -- partitions and structural checker
[]             -- failing structural blocks
true           -- use/edge/exit/x6 checker
(true, true)   -- deleted-jump ranks and frame intervals
(true, true)   -- bounds CFG and pool demands
true           -- x30 link typing
(3979, 158)    -- ordinary accesses covered/uncovered by frame rules
```

[observed] It passes in **11.701 seconds, RSS ≤1.463 GB**;
`raw/layoutpf/verify-ws4vl877/summary.json`. This is evaluation acceptance,
not a kernel theorem asserting the entire large certificate accepts. Small
positive/negative fixtures are proved by `decide +kernel`.

## Session 2: proved boundary per obligation

[observed] **Obligation 1 is closed.** `Layout.partitions` uses recursive
contiguous chains, retaining zero-length new blocks. `Partition.lean` proves
`permutation_inverses`, `physical_members`, `checked_block_bounds`,
`checked_old_cover`, `checked_new_cover`, `relocate_word`,
`relocate_word_range` and `relocate_suffix` from the checker. Deleted
coordinates may map to a boundary; strict new-code bounds apply to retained
words.

[observed] **Obligation 2 is partial.** `AddressUse.pure_sound` proves every
supported nonmemory scalar/vector instruction preserves `Related`, with
data-typed scalar inputs and updated destination types. Related equates data,
SP/NZCV/vectors, relates links by continuation, pools by common offsets, and
parameterizes memory. Guarded `data_load_sound`/`data_store_sound` cover memory.
`FramePlacement.load_guard`/`store_guard`, `static_guard_sound`,
`keepsFrame_sound` and `frame_register_checked` discharge fixed-frame guards
and x6 stability. Establishing other ordinary footprints is still open.

[observed] **Obligation 7 has a finite certificate and sound local rules.**
`UseCertificate`, `checkRule`, `afterRule`, explicit `Guards`, and
`checkUsesFast` are finite decoded-word/type/CFG checks. `checkUsesFast_rule`
derives actual paired instructions and relocation from accepted checks.
The central new theorem is **`Layout.AddressUse.live_rule_sound`**:
finite instruction-rule acceptance plus Related, explicit Guards and restore
readiness imply Related of **the actual `Arm64.exec` results**, with updated
types and initialization mask. `checked_retained_live_step` obtains the
paired word/map and next environments from the fast whole-image check.
**The semantic Guards remain premises; the finite type checker does not
pretend to prove ordinary address separation.**

[observed] The checks are currently separate: Layout.check remains structural;
use, frame/home, bounds and rank checks add finite restrictions. No combined
end-to-end checker is claimed sound. Completion requires adding checked
machine-site origin/range evidence and proving the resulting conjunction
constructs Transfer, not treating current structural acceptance as that proof.

[observed] `MemoryPolicy` separates compared bytes, eight-byte link slots and
translated pool bytes. `LiveRel` relates only initialized slots. `live_entry`
derives initial unreadiness from the actual InputContract; no relation on
arbitrary private entry bytes is assumed. `live_save_sound`, `live_store` and
`live_restore_sound` maintain ready slots. `restore_ready_from_safety` derives
actual reload readiness from old all-prefix DataSafe. `checked_initialization`
and `ghost_rule_step` connect all accepted rules to the existing ghost machine.

[observed] `AddressUse.rule_sound` also proves ADR/literal/pool arithmetic,
BL/RET and conditions. `Resume` separates external return from concrete
BL-created links. `call_guard_checked` and `resume_checked` connect them to
checked zero/one-step resumption trampolines. `resume_internal_edge`,
`successor_coordinate` and `checked_bounds_step` derive actual pending CFG
edges, including RET, from link provenance rather than assuming return-edge
membership from a valid PC alone.

[observed] **Finite pool bounds close for V2’s recipe.** `Bounds.check` checks
every incoming edge for eleven phases spanning unsigned index <309, CBZ,
index multiplication, ADR and ADD. `transfer_sound`, `trace_facts`,
`entry_facts` and `demanded_pool_guard` prove those facts sound. The producer’s
phase guesses are untrusted; invented invariants without the establishing
guard are kernel-rejected. Whole V2 bounds/demand checks accept. This requires
no general range/alias solver, but joint runtime invariant integration remains.

[observed] `IndexedRules.lean` additionally proves `indexed_rule_sound`,
`direct_unsigned_bound` and `indexed_byte_pool_guard` for register-offset
memory and direct CMP/B.HS. These are local laws for the route experiment’s
pool-access pattern, not an integrated whole-route certificate.

## Why the narrow disciplines do not yet close the core

[observed] V2 has 4,174 memory instructions: 4,015 x6-relative (3,979 ordinary
and 36 link save/restores), plus one pool load and **158 ordinary other-base
accesses: 122 loads, 36 stores**. Finite frame interval checks exclude all 18
slots for all 3,979 ordinary frame accesses. Some other bases come from pointer
homes/descriptors; 24 dereferences use x16. This census does not prove origins.

[observed] Fixed slots alone are insufficient: `UseObstructions.alias_old_result`
and `alias_new_result` both return at PC 256 with restored x30, but x0 changes
**12 → 8**. All explicit links stay in x30/fixed slots/BL/RET; an ordinary
scalar-equal x1 loads the changed saved-link bytes. The kernel theorem
`BoundsTests.alias_all_finite_checks` proves structural, use/edge/exit/x6,
bounds/demand and progress checks **all accept**. `alias_guard_impossible`
proves its public-load guard impossible when that slot is hidden. The strict
fixed-frame guard rejects the offending ordinary load.

[observed] Load-base-only pool pointers also need bounds: the `range_*` fixture
does ADR, adds 256 and loads outside the preserved pool. Both return but x0
changes **12 → 8**. Structural/type checks accept; the finite bounds/demand
discipline rejects its unestablished range. Numeric pool-address results,
copying links as scalar data and storing pool pointers are kernel-rejected.
Session 1 also has simpler raw ADR/link escape counterexamples.

[inferred] These refute insufficient raw-result/state interfaces. They do
**not** supply a counterexample to the fully quantified source-level Refines
implication: no old source-level refinement for the fixtures was constructed.

[inferred] The narrow link/pool rules therefore close local typing, saved-slot
liveness and finite V2 pool arithmetic, but **do not close the lexer theorem**.
The 158 ordinary accesses still need full-byte public/separation evidence.
Scalar equality proves equal addresses, not that those addresses avoid private
links or protected image/pool bytes. Old machine access safety alone permits
access to initialized private slots, as the alias fixture demonstrates.

[observed] A final narrower probe checks the actual V2 compiler allocation:
`checkHomeOffsets` accepts all **1,241 homes across 18 frames**, including
**17 indirect-home declarations**, against the same 18 link slots (3.185 s,
RSS ≤1.561 GB; `raw/layoutpf/verify-sknxloef/summary.json`).
`home_pointer_guards` turns checked home-pointer provenance into compared-byte
and store-separation guards. `binding_indirect_pointer` extracts that
provenance from the existing compiler BindingRel. This addresses the local
private-home case; it **does not** prove BindingRel
at those machine sites or discharge the 24-site group globally.

[observed] `Layout.HomeKernel.actual_checked` additionally kernel-proves this
finite home check for the **actual** `S4V2R.V2.shapeRecipeImage.allocation`,
using the existing successful-compilation/placement theorem to bind the
allocation. It passes in 2.312 s, RSS ≤2.434 GB, and prints only the three
allowed axioms (`raw/layoutpf/verify-ef4d7_23/summary.json`). This component
kernel result does not imply full layout-certificate acceptance or Transfer.

[observed] The component proofs are preserved in the package as
`Layout.V2Homes.allocation_checked` and `actual_allocation_checked` in
`Layout/V2HomeBoundary.lean`, included in the default build/audit. They use
the shared BindingRel that S4Homes.StateRel also uses (S4Homes/Relation.lean).

[observed] `source_access_avoids_slot` proves existing **source** AccessAllowed
evidence with a non-frame role excludes every saved-link byte. The new checker
does not reconstruct that evidence at the 158 machine sites. Endpoint Refines
does not expose a ready-made per-PC source/home invariant.

[inferred] A raw-word solution needs provenance/range flow through registers
and stored/reloaded pointer homes, including loop indices and descriptors.
A compiler-coupled certificate could replay existing S3/S4 source-event/home
relations and avoid general Arm64 alias analysis. Both public-source exclusion
and private-home exclusion now have proved local bridges. Correspondence at every
machine site and composition after layout remain work. Neither approach was
chosen as production architecture here.

[observed] The route experiment `raw/v2promo/gap-parity-ranges.s` uses fixed
x30 slots and one ADR followed by `ldrb w10, [x1, x9]`, under a moved-index,
CMP-immediate/B.HS guard. Many other ordinary accesses are register-indexed.
V2’s whole-image use checker rejects that addressing mode; local indexed laws
now exist. The exploratory parser cannot reconstruct that source’s complete
CFG because it also contains `.long` words; no route checker acceptance or
exact machine-site census is claimed. The future proved route image may differ.

## Composition and exact remaining obligations

[observed] The model fetches code and reads data from the same byte memory.
BL saves concrete PC+4; ADR/literals use concrete PC; RET reads a concrete
register. Existing byte/decode lemmas helped, but re-encoding fields alone
does not prove execution transport.

[observed] `checked_pool_bytes`, `fetch_checked` and `placed_store` prove
suffix pairing, actual placed fetch and guarded placement preservation.
`SafetyFrames.placed_prefix_of_entry` derives placement at every actual old
prefix from the actual InputContract/ArtifactEntryFor and all-prefix DataSafe;
`frame_at_prefix` combines that witness, fetched-PC validity and the finite
x6 check to prove x6 constant on every actual old prefix. These require no
assumed fresh placement at each step.
`PCRelation.lean` handles arbitrary-base branch/body/deletion/trampoline PCs
and complements; B.cond, CBZ/CBNZ and TBZ/TBNZ have accepted-word bridges.
`AddressUse.checked_deleted_step` ties actual old-one/new-zero ghost execution
to the checked type-flow, relocated PC and decreasing rank. The accepted
inserted terminator supplies its actual administrative jump through
`checked_inserted_fallthrough`, preserving registers/memory/flags/ghosts.
`Progress.simulate_until` lifts zero-or-more-step
simulation until external return, with a decreasing zero-step rank.
`positive_after_rank`, `before_external_return` and `check_rank` prove its
progress/monitor/certificate facts. **No checked layout has yet been assembled
into `Progress.Until` or Transfer.**

[observed] Original IDs retained; this is the exact remaining list:

| ID | Proved part and remaining work |
|---|---|
| 1 | **Closed:** partitions, inverses, bounds/cover and coordinate map, including deleted boundaries. |
| 2 | Pure scalar/vector laws and guarded memory laws closed. Establish non-x6-base ordinary site footprints and global Related. |
| 3 | Initial suffix, placed fetch, store framing and actual old-prefix placement from entry/DataSafe closed. Maintain new-image placement/valid-PC and integrate the paired extent/no-wrap facts. |
| 4 | Local BL/resume/continuation/trampoline laws closed. Integrate global control simulation. |
| 5 | Actual ghost entry/readiness/live save/store/restore and checked ancestor-home separation laws closed. Establish site provenance, discharge ordinary alias guards and maintain paired ghosts globally. |
| 6 | Finite V2 bound/address CFG and demands closed; indexed local laws closed. Integrate the joint actual-run invariant and other supported patterns. Current narrow typing rejects pointer spills/escapes. |
| 7 | Finite use/home-offset checkers, guarded/live rules and checked retained-step/environment bridge closed. Add machine-site origin/range evidence, its runtime correspondence and the combined checker; no unconditional checker soundness. |
| 8 | Ranked monitored run lift, rank check, link-derived return edges, checked deleted one/zero paths, inserted administrative paths and all three complement bridges closed. Compose the complete checked block/edge simulation into Until, including every administrative prefix. |
| 9 | Transport all-prefix data/fetch safety, ghosts, immutable regions, SP and reserved-register monitors. Local equality/path/ghost laws are available. |
| 10 | Prove paired universal entries, metadata compatibility/coverage, declaration-specific alignment, extents and return-outside facts. |
| 11 | Prove source execution/observation/access/immutable-safety congruence under paired images, extents and pool placements. |
| 12 | Integrate final external return and ABI. completion_unique/of_completions/refines_of_transfer already close the endpoint given their premises. |
| 13 | Stage large kernel acceptance and final headline audit; bind/instantiate actual proved route-(b) image. V2 evaluation/binding is not a new refinement. |

[observed] No `sorry`, added `axiom` or `native_decide` is used. The separate
session-1 scratch file only defines uninhabited propositions RequestedEndpoint,
SufficientEndpoint and LocalSimulationEndpoint, outside build targets. **No
scratch theorem with sorry exists.**

## Both sessions’ measured rates and revised price

[observed] Times include reads, edits, failed formulations and checking.
Sources: date -u milestones, `raw/layoutpf/lean-runs.jsonl` and guarded verifier
summaries. Session 1’s historical report is `raw/layoutpf/PILOT-session1.md`.
All checks ran on shared Studio B; these are proof-pilot wall times, not
official product-performance measurements. No lexer performance was retimed.

| Session 1 part | UTC, 2026-10-27 | Hours |
|---|---|---:|
| Orientation/certificate/checker/V2, M1 | 18:09:07–18:16:15 | 0.119 |
| Finite-run lift/exact Refines interface, M2 | 18:16:15–18:18:59 | 0.046 |
| Obstructions/metadata/fixtures/paths/wiring | 18:18:59–18:27:24 | 0.140 |
| Memory primitives/checked B.cond bridge | 18:27:24–18:32:18 | 0.082 |
| Audit/binding/failed kernel probes/draft | 18:32:18–18:42:54 | 0.177 |
| Report/repository gate | 18:42:54–18:48:02 | 0.085 |
| **Total** | **38 min 55 sec** | **0.649** |

[observed] Session 2 obligation intervals:

| Part | UTC | Hours |
|---|---|---:|
| 1: partition/permutation/map | 18:49:33–18:51:56 | 0.040 |
| 2: ordinary pure instructions | 18:51:56–18:57:20 | 0.090 |
| 7: policy/rules, alias/range refutations, finite checker | 18:57:20–19:13:40 | 0.272 |
| 5–7: frame/pool guards, fast deduplicated V2 checking | 19:13:40–19:36:05 | 0.374 |
| 3–5/7: live slots, calls/literals, source exclusion, fetch | 19:36:05–19:50:40 | 0.243 |
| 2/8: PCs, return masks, ranked monitored lift | 19:50:40–19:57:26 | 0.113 |
| 6: finite bound/address checker and V2 evaluation | 19:57:26–20:15:18 | 0.298 |
| 2: x6 checker, kernel fixtures, inspections | 20:15:18–20:22:42 | 0.123 |
| 7: all-rule live lift and actual ghost step | 20:22:42–20:26:29 | 0.063 |
| 6/8: link-derived actual CFG edges/final V2 checks | 20:26:29–20:32:48 | 0.105 |
| 7/route probe: indexed rules and direct guard | 20:32:48–20:34:20 | 0.026 |
| Exact obligation audit/report and full 36-module audit | 20:34:20–20:39:28 | 0.086 |
| 8: checked deleted progress, compare/test bridges, inserted administrative path | 20:39:28–20:44:05 | 0.077 |
| 3/2: readonly safety, actual prefix placement and x6 invariance | 20:44:05–20:48:25 | 0.072 |
| Source/home interface audit, finite home separation and actual V2 allocation probe | 20:48:25–20:54:38 | 0.104 |
| Final package audit and repository checking | 20:54:38–20:56:38 | 0.033 |
| 13: staged home kernel checks, actual-image binding, maintained component and final gates | 20:56:38–21:00:45 | 0.069 |
| Exact residual/price audit and handoff | 21:00:45–21:09:00 | 0.138 |

[inferred] Session 1’s 0.082-hour/five-minute memory/control slice measured
cheap reusable primitives; it was too weak as the main unit. Session 2’s
**0.272 h** integrated address-use checkpoint and **0.298 h** finite
bound/address invariant are better anchors. Use **0.28 h per integrated
checkpoint**. The 0.026 h indexed probe supports expecting local addressing
laws to be cheaper than provenance/global transport. This is a local proof
rate, not a demonstrated linear completion rate.

[inferred] The unit counts are judgment multipliers, not observations:

| Remaining work | Integrated units | Additional hours |
|---|---:|---:|
| Ordinary provenance/ranges and joint runtime invariant | 12–36 | 3.4–10.1 |
| Checked PC/fetch/ghost paths, progress and prefix safety | 8–24 | 2.2–6.7 |
| Paired entries, metadata/coverage, source congruence, ABI | 12–36 | 3.4–10.1 |
| Staged kernel acceptance and generic audit | 4–12 | 1.1–3.4 |
| **Generic remaining, rounded** | **36–108** | **10–30** |
| Proved route-(b) producer/binding, guard/mode extensions, integration/audit | — | **2–8** |
| **Combined remaining** | | **12–38** |

[inferred] Including the pilot box gives **15–41 total lane-hours**. The old
12–35 remaining forecast now rests on tested core rules/refutations/invariants;
the instance upper band grows for addressing/guard differences and the actual
proved route image still to come. A failed provenance or entry architecture
could exceed this band. Unrestricted raw-result preservation is false.

[inferred] Against the borrowed 10–26 h floor: NZCV, byte operations, local
indexed loads and rank lifting were inexpensive with existing lemmas. Concrete
links/pool pointers force typed memory; ordinary aliases, evolving placement,
universal entries, source congruence and prefix monitors exceed a block-graph
argument. The lower end is similar; 26 h is not substantiated as a cap. Excludes
earlier route optimization proofs, official timing and assumed speedup transfer.

## Failed formulations, decisions and resources

[observed] Failed attempts led to alternatives: imperative partitions to
recursive chains; whole-memory equality to public/private/translated memory;
all-slot entry relations to initialized-slot relations; load-base typing to
finite bounds; assumed RET edges to link-derived edges; unranked zero-step
lifting to monitored decreasing rank. Development namespace/normalization/
dependent-match errors were corrected; none is represented as a proved result.

[observed] Huge repeated row constructors and per-word block searches caused
300/120/30/60-second use-check probe caps. Shared templates and direct block
traversal reduced acceptance to about 8 seconds, then 11.7 seconds with all
final bounds/link/progress checks. Probe artifacts remain ignored in raw/.

[observed] Session 1’s two full `decide +kernel` probes hit 120-second caps;
the sampled second reached **31.474 GB**, below the stop threshold. Large
kernel acceptance remains open. The final verifier samples actual Lean-child
RSS, invokes one child at a time with `-M 30000 -j 1`, uses a 38-GB/timeout
guard and warm path dependencies, and never builds dependencies or cleans .lake.

[observed] One session-2 discipline error: FrameGuards compilation overlapped
an active V2 evaluation for approximately **0.38 seconds at 19:17:08 UTC**.
It was acknowledged on detection; subsequent Lean runs were serial. Some early
raw wrapper RSS records undercount the child; final verifier numbers sample it
directly. Sandbox ps is unavailable.

[inferred] Extra pilot choices: recursive chains, data/link/pool/dead tags,
shared untrusted templates, fixed x6 slots with ghost readiness, conservative
exit masks, an eleven-phase lexer-specific automaton, explicit footprint
premises and separate indexed rules. These are not ratified production policy
or new process apparatus.

## Verification and handoff

[observed] Reproduction commands require fresh output paths:

```sh
python3 validator-layout/verify.py
python3 validator-layout/check_v2.py --out raw/layoutpf/V2Session2Final.lean --bind
python3 validator-layout/verify.py --lean-file raw/layoutpf/V2Session2Final.lean
python3 validator-layout/check_uses.py --out raw/layoutpf/V2UsesSession2Final.lean
python3 validator-layout/verify.py --lean-file raw/layoutpf/V2UsesSession2Final.lean
npm run check
```

[observed] Final verification, timestamps, file inventory and end-of-box
measurement follow. The final interval is closed at the recorded handoff below.

[observed] Session-2 verification:

| Command/family actually run | Result |
|---|---|
| `python3 validator-layout/verify.py` | **42/42 modules, 151 axiom reports, zero failures.** All reports use only propext/Classical.choice/Quot.sound, or no axioms. 45 fixture/obstruction theorems compile. Final source run: `raw/layoutpf/verify-opask9tc/summary.json`; peak ≤2.512 GB. |
| `python3 validator-layout/check_v2.py --out raw/layoutpf/V2Session2Final.lean --bind`, then `python3 validator-layout/verify.py --lean-file raw/layoutpf/V2Session2Final.lean` | **Pass:** partitions/check true, zero failing blocks, old-word binding with allowed axioms. 7.371 s, ≤2.502 GB; `verify-lfze4222`. |
| `python3 validator-layout/check_uses.py --out raw/layoutpf/V2UsesSession2Final.lean`, then `python3 validator-layout/verify.py --lean-file raw/layoutpf/V2UsesSession2Final.lean` | **Pass:** all finite use/frame/bounds/progress/link checks true; frame-guard census 3979/158. 11.701 s, ≤1.463 GB; `verify-ws4vl877`. |
| `python3 validator-layout/verify.py --lean-file raw/layoutpf/V2HomesSession2.lean` | **Pass:** actual image allocation home-offset check true; 18 frames/1241 homes/17 indirect declarations. 3.185 s, ≤1.561 GB; `verify-sknxloef`. |
| `python3 validator-layout/verify.py --lean-file raw/layoutpf/V2HomesKernelSession2.lean --timeout 120` | **Pass:** kernel acceptance for the explicit shape allocation. 1.979 s, ≤1.939 GB; `verify-vjz3pg3o`. |
| `python3 validator-layout/verify.py --lean-file raw/layoutpf/V2HomesBoundKernelSession2.lean --timeout 120` | **Pass:** the same check kernel-bound to the actual V2 image allocation; both theorem axiom reports allowed. 2.312 s, ≤2.434 GB; `verify-ef4d7_23`. |
| Individual guarded `lake env lean -M 30000 -j 1 -o ... Layout/<module>.lean` development runs | Final modules pass. Failed proof formulations and timed probes described above; argv/status/timestamps in `raw/layoutpf/lean-runs.jsonl`. |
| Explicit Python AST/JSON/whitespace/source-cap/reference/admission/scope checks | **Pass:** 51 maintained files, 46 sources (43 Lean including scratch, 3 Python), 47 precise refs, largest source 341 lines; all changed/untracked paths inside validator-layout. `raw/layoutpf/explicit-session2-checks.json`. |
| `git diff --check`; protected-path `git diff --exit-code -- validator validator-s4v2r validator-s4homes validator-s4shape validator-s6 showcase/lexer/fragment/ir showcase/lexer/arm-d/image` | **Pass:** protected tracked paths unchanged. Scope check also checks every changed/untracked filename. |
| `npm run check` | **Pass:** seven budget categories, **22/22** caps regressions, issue format, **129 LLP docs / 4828 refs / 7277 files**, zero errors/unchecked refs. Final invocation 21:00:39–21:00:44 UTC, 5.25 s including wrapper; `raw/layoutpf/npm-session2-final.{json,log}`. |

[observed] Session 1’s verification was 13 modules/35 axiom reports, a successful
10.596 s V2 evaluation/binding and complete text reassembly comparison, two
incomplete 120 s kernel probes, and a passing repository gate. Its source/run
details remain in the historical report and raw logs. The missing-local-trace
`lake --no-build build Layout.Audit` probe rebuilt no dependency; direct serial
verification superseded it.

[observed] Caps uses tracked-file discovery and staging is forbidden in this
lane. Explicit checks cover new files now; the orchestrator must rerun the
repository gate after adding them. No commit, staging, stash, reset, checkout,
push, subagent, remote command, held-out tuning, existing-proof edit, frozen-IR
edit, deployed-image edit, or dependency rebuild was performed.

[observed] Session 2 changes **four tracked files**: Layout/Checker.lean
(recursive partition check), Layout/Audit.lean (imports/axiom reports), verify.py
(serial module/generated-file checks and audit counting), and this report.
It adds **30 maintained files**, all in validator-layout:

- `Layout/{Partition,RegisterRelation,Ordinary,FrameRegister,AddressMemory,
  AddressRules,UseChecker,UseCertificate,FrameGuards,StaticUseGuards,PoolGuard,
  LiveSlots,LiveRules,SourceGuards,HomeGuards,ImageMemory,SafetyFrames,
  CheckedAddress,PCRelation,CheckedConditions,Progress,Bounds,ControlFlow,
  DeletedStep,InsertedStep,IndexedRules,UseObstructions,BoundsTests,V2HomeBoundary}.lean`.
- `check_uses.py`, an untrusted V2 certificate producer and footprint inventory.

[observed] Generated arrays, kernel probes, assembly inventories and logs stay
ignored under raw/layoutpf; proof outputs stay in this new package’s .lake.

[observed] Milestones (UTC, 2026-10-27; original date-u records and subsequent
compile/check timestamps are retained):

| Session/milestone | UTC | Result |
|---|---|---|
| 1 start | 18:09:07 | Pilot box starts |
| 1 M1 | 18:16:15 | Structural checker accepts V2 by evaluation |
| 1 M2 | 18:18:59 | Exact composition interface/run lift |
| 1 M3/M4 | 18:42:54 | Remaining obligations listed; full V2 refinement skipped |
| 1 M5 | 18:45:53 | Report and gate |
| 1 handoff | 18:48:02 | Historical early handoff, superseded by continuation |
| 2 start | 18:49:33 | Continue against unchanged 21:09 deadline |
| 2 M2 update | 19:13:40 | Finite typed certificate and guarded rule soundness |
| 2 M1 update | 19:36:05 | First successful fast V2 use-check evaluation |
| 2 core update | 20:15:18 | V2 finite bounds/address demands accept |
| 2 progress update | 20:44:05 | Checked deleted/inserted paths and compare/test bridges |
| 2 alias update | 20:54:38 | Finite home-allocation guard probe accepts |
| 2 M3/M4 update | 20:58:46 | Exact residual list audited; component kernel checks pass; full refinement remains skipped |

[observed] **M5/report finalization and handoff: 2026-10-27 21:09:21 UTC.** Proof work closed at 21:09 UTC. This timestamp records report-only finalization after the deadline; the first timestamp recorder rejected its late invocation. No proof work resumed, and no commit or staging occurred.

[observed] Session 2 used **2.324 lane-hours**; both active sessions total **2.973 hours**. The original box from 18:09:07 to this handoff measures **2.998 hours** (the 91-second inter-session gap is included in the box). The forecast is 12–38 additional hours, approximately 15–41 including the measured box. The core/end-to-end theorem remains open exactly as listed above.
