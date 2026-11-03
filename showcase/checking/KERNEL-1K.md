# Kernel diagnosis: layout-dscan

[observed] Lane sc-ck1k, Studio B. Start **2026-11-03 01:10:41 UTC**; hard
stop **03:40:41 UTC**. Measurements and analysis only; no commits, agents,
network, remote commands, stashes or changes to existing validator packages.
The original dirty profiling/cache files are left untouched by this lane. Diagnostic sources are
in `validator-diag1k/`; raw logs, commands, load, process state, RSS samples
and graph projections are in root-ignored `raw/ck1k/`.

[inferred] **Prioritize the re-layout levers:** remove repeated fixed decoder
inventory setup across the 940 block decisions, and remove list-backed array
indexing from the partition proofs. The point projection is **590.9 → 188.1
serial kernel seconds**, or **147.7 → 47.0 seconds** for max(CP, sum/4).
This is a kernel-work projection, not authenticated acceptance or an idle-machine
N=4 measurement. The local-block extrapolation alone makes that bound range
35.6–70.4 seconds under the stated sensitivity; this lane does not clear T1.

[observed] Context read: LLP 0000, empty foundation and the current inventory,
[LLP 0010.002 §§1–3/8](../../llp/0010.002-cheap-checking.plan.md),
[PROFILE.md](PROFILE.md), [PROFILE-LAYOUT.md](PROFILE-LAYOUT.md),
[CACHE.md](CACHE.md), and `validator-checkcost/CK1Z.md` and its split-diagnosis
sources. Applied `llp-orient` and `style`. `ZContract` was not measured again.
The scratch lakefile requires **only `../validator-layout`**. Its manifest is
seeded from the already-built local path closure; no dependency build or update
was requested.

**Method and limits**

[observed] `InspectTerms.lean` inspects the original stored declarations;
`TermStats.lean` counts structural Expr occurrences without normalization.
`Probes.lean` names each proposition and its Decidable instance without proving
it during compilation. `Measure.lean` constructs the ordinary proof shape
`of_decide_eq_true p dec (Eq.refl true)` and times exactly
`Kernel.Environment.addDeclCore 0 0`. In `copy` mode it checks the original
stored type/value under a fresh name. The imported environment is trusted,
as in 0b's selection-only controls; these runs never write cache acceptance.

[observed] Each part runs in a fresh guarded process with
`LAKE_JOBS=1 LEAN_NUM_THREADS=1 LEAN_GUARD_GB=40`. The wrapper also samples
its complete process tree and stops it at 39.8 GB. Peak below means the
**0.1-second sampled process-tree peak**, including startup/import, in decimal
GB. It is not a heap census or a subroutine-only allocation count. The import
floor is about 3.3–3.4 GB. Independent parts lose conversion sharing and
partially overlap; **their times and peaks must not be added to reconstruct
the monolith**.

[observed] Every measured row retains start/end full uptime and the available
S6/cache ledger state in its JSON. `other-work.jsonl` adds read-only libproc
samples: F = the existing `leanchecker --fresh S6Final.Axioms`; C = the
orchestrator's cache workers. Earlier rows predate PID sampling, and the first
observer's old cache PIDs disappear when the orchestrator replaces workers;
those rows report unavailable state rather than assuming a pause. The later
observer follows available cache metadata. Orchestrator continuations 3/4 wrote
their metadata under `raw/ck1e/`; `external-row-context.json` preserves the nearest
0.25-second scheduler/RSS sample for every row across both raw roots, including
the number of active jobs. Job state is distinct from BSD run/sleep state. No external process
was signalled. Uptime/state shown in tables is at the row's start.

[observed] Lean exposes no unfold counter here. Counts below are literal
sizes, structural term sizes, or explicitly described **source-level operation
counts**, not measured kernel-unfold totals. Array getter semantics come from
the installed Lean 4.34.1 source: `Init/Prelude.lean:3201,3292` makes an Array
wrap a List and `Array.getInternal a i` reduce to `a.toList.get ⟨i,h⟩`.
`Array.all` uses indexed iteration (`Init/Data/Array/Basic.lean:1425`).
The compiled extern implementation does not replace these kernel reductions.
No kernel tracing or recursion-depth failure is used as an operation counter.

**1. SliceG partition/permutation**

[observed] Representatives: `positions_order._proof_1` and `new_chain._proof_1`;
`blocks_positive` is an additional representation probe. Statements are the
940-element inverse-map check and
`chain Block.newStart Block.newWords 0 map.physical 4266 = true`.
The decision values have 533 and 157 Expr occurrences, applying
`of_decide_eq_true` and ending in `Eq.refl Bool true`; neither is a large stored
proof. `map.physical` is `order.toList.filterMap (blocks[·]?)`.
There are 940 blocks, 940 order entries and 940 positions. Original/new code
prefixes are 4,423/4,266 words; complete images have 6,105/5,948 words.

| [observed] Part / raw tag | Kernel s | Peak GB | Uptime; concurrent state |
|---|---:|---:|---|
| Inverse composition, full (`probe-positions_order`) | 39.589 | 18.276 | 17:15  8 users, load averages: 6.12 5.50 5.13; F: launch ledger; PID not sampled; C: layout-populate-orch1, 4/4 jobs active |
| Order lookup, only isSome (lazy) (`probe-order_lookup`) | 0.062 | 3.459 | 17:16  8 users, load averages: 6.30 5.62 5.19; F: run; C: layout-populate-orch1, 4/4 jobs active |
| Order lookup forcing each Nat (`extra-forcedOrder`) | 18.408 | 10.705 | 17:33  8 users, load averages: 5.58 5.80 5.67; F: run; C: layout-populate-orch4, 3/3 jobs active |
| Positions lookup forcing each Nat (`extra-forcedPositions`) | 18.438 | 10.705 | 17:33  8 users, load averages: 5.49 5.77 5.66; F: run; C: layout-populate-orch4, 3/3 jobs active |
| Sequential order.toList scan (`probe-order_list`) | 0.031 | 3.438 | 17:16  8 users, load averages: 6.19 5.61 5.19; F: run; C: layout-populate-orch1, 4/4 jobs active |
| Positive block lengths, Array.all (`probe-blocks_positive`) | 18.760 | 10.872 | 17:16  8 users, load averages: 6.18 5.62 5.19; F: run; C: layout-populate-orch1, 4/4 jobs active |
| Same positive-length check, List.all (`probe-blocks_positive_list`) | 0.027 | 3.437 | 17:16  8 users, load averages: 6.40 5.71 5.24; F: run; C: layout-populate-orch1, 4/4 jobs active |
| Physical new chain, full (`probe-new_chain`) | 19.109 | 10.887 | 17:16  8 users, load averages: 6.40 5.71 5.24; F: run; C: layout-populate-orch1, 4/4 jobs active |
| Physical-list length only (lazy) (`probe-physical_size`) | 0.069 | 3.464 | 17:17  8 users, load averages: 6.39 5.76 5.27; F: run; C: layout-populate-orch1, 4/4 jobs active |
| Full physical-list equality bridge (`probe-physical_bridge`) | 19.211 | 10.919 | 17:17  8 users, load averages: 6.39 5.76 5.27; F: run; C: layout-populate-orch1, 4/4 jobs active |
| Chain on literal physical list (`probe-chain_literal`) | 0.036 | 3.446 | 17:17  8 users, load averages: 6.40 5.81 5.30; F: run; C: layout-populate-orch1, 4/4 jobs active |

[observed] Merely asking whether a getter returns `some` does not force its
contained element. The 0.062-second order probe and 0.069-second physical-length
probe therefore do **not** price value lookup. Forcing the Nat payload costs
18.41/18.44 seconds. The inverse composition costs 39.59 seconds. The two
array indices range over permutations, each summing to 441,330: a strict
source-level evaluation of one inverse check entails 882,660 predecessor steps
in list getters (883,600 element visits including bases), before bounds,
instance and arithmetic work. Actual kernel unfolds may differ through sharing.
The array-to-list positive-length rewrite changes 18.760 to 0.027 seconds.

[inferred] Diagnosis: repeated linear access into literal arrays, rather than
String equality, tree balancing, StateT/Except or distinctness. The literal
physical chain is cheap, but **its direct bridge still costs 19.211 seconds**;
precomputing that one list alone does not remove the indexed construction.

[inferred] Lever, **2–3 lane-hours**: retain normative arrays and statements;
use a proof-side balanced/chunked block/order/position getter with a generic
lookup correspondence, proved from a sequential flattening equality, and use
`Array.all_toList` for positive lengths. Flattening/lookup bridges must be
charged. This tree bridge is **not implemented by this lane**. The model budgets
1 second for it, 0.9 seconds per inverse check, 8% of the original physical-chain
cost and the measured list/array ratio for positivity. It projects **103.7 s
re-layout / 94.8 s new-dscan serial savings**. Alone it cuts re-layout CP
36.65 → 2.40 s; new-dscan CP is unchanged because quote checks dominate.

**2. Local blocks: heaviest and median**

[observed] 0b's 1,912-unit re-layout family comprises 940 decisions, their
940 wrappers and 32 assembly units. The heaviest decision is block 43
(2.078 s); the median of the 940 decisions is block 906 (0.446 s).
The wrapper is an `Eq.trans`/`congrArg` chain: a reflexive array-to-literal block
pin, `searched_eq`, then its `decide` auxiliary. Each decision has 181 Expr
occurrences. Block 43 is `(281,74,2424,.unchanged)`, with a 73-word body and
old/new tail 354/2497. Its tail is an unconditional branch, so hypothetical
fallthrough probes are excluded below. Block 906 is
`(4254,1,297,.unchanged)`, a conditional branch with an empty body and a real
fallthrough check.

| [observed] Part / raw tag | Kernel s | Peak GB | Uptime; concurrent state |
|---|---:|---:|---|
| Block 43 full searched check (`probe-b43_full`) | 2.281 | 4.170 | 17:17  8 users, load averages: 6.40 5.81 5.30; F: run; C: layout-populate-orch1, 4/4 jobs active |
| Block 43 body (`probe-b43_body`) | 2.147 | 4.141 | 17:17  8 users, load averages: 6.37 5.81 5.30; F: run; C: layout-populate-orch1, 4/4 jobs active |
| Block 43 tail instruction (`probe-b43_tail`) | 0.423 | 3.614 | 17:17  8 users, load averages: 6.34 5.82 5.31; F: run; C: layout-populate-orch1, 4/4 jobs active |
| Block 43 reads forcing word values (`extra-b43ForcedReads`) | 0.282 | 3.402 | 17:34  8 users, load averages: 5.96 5.84 5.69; F: run; C: layout-populate-orch4, 3/3 jobs active |
| Block 43 decode recognition (isSome) (`probe-b43_decode`) | 2.231 | 4.153 | 17:17  8 users, load averages: 6.45 5.86 5.33; F: run; C: layout-populate-orch1, 4/4 jobs active |
| Block 43 full word/instruction gather bridge (`extra-b43Gather`) | 2.455 | 4.041 | 17:34  8 users, load averages: 6.04 5.86 5.70; F: run; C: layout-populate-orch4, 3/3 jobs active |
| Block 906 full searched check (`probe-b906_full`) | 0.506 | 3.646 | 17:18  8 users, load averages: 6.38 5.86 5.33; F: run; C: layout-populate-orch1, 4/4 jobs active |
| Block 906 tail instruction (`probe-b906_tail`) | 0.465 | 3.634 | 17:18  8 users, load averages: 6.35 5.86 5.34; F: run; C: layout-populate-orch1, 4/4 jobs active |
| Block 906 fallthrough (`probe-b906_fallthrough`) | 0.045 | 3.453 | 17:18  8 users, load averages: 6.32 5.86 5.34; F: run; C: layout-populate-orch1, 4/4 jobs active |
| Block 906 decode recognition (isSome) (`probe-b906_decode`) | 0.407 | 3.605 | 17:18  8 users, load averages: 6.22 5.85 5.34; F: run; C: layout-populate-orch1, 1/4 jobs active |
| Block 906 mask scan, generated forms (`extra-mask906`) | 0.394 | 3.435 | 17:34  8 users, load averages: 6.04 5.86 5.70; F: run; C: layout-populate-orch4, 3/3 jobs active |
| Block 906 mask scan, literal masks (`extra-mask906Pinned`) | 0.019 | 3.270 | 17:34  8 users, load averages: 5.96 5.85 5.70; F: run; C: layout-populate-orch4, 3/3 jobs active |
| 192 mask-pair equality bridge (`extra-masksBridge`) | 0.424 | 3.444 | 17:34  8 users, load averages: 6.04 5.86 5.70; F: run; C: layout-populate-orch4, 3/3 jobs active |
| All reachable fixed decoder/checker helpers (`helper-cost2`) | 0.625 | 3.476 | 17:49  8 users, load averages: 5.08 5.21 5.35; F: run; C: layout-populate-orch4, 3/3 jobs active |

[observed] `Arm64.decode` runs `forms.findSome?`, then the selected parser.
`forms` is a fixed `Id.run` program with nested loops, String comparisons,
mask arithmetic and 192 successive singleton appends
(`Validator/Arm64/Decode.lean:209–314`). Fully materializing that append program
has 18,336 prefix-copy cons operations at source level, independently of image
size. Block 906's word matches form index 156; its mask scan alone costs
0.394 s versus 0.019 s on literal masks. This isolates generated inventory
setup/search from operand parsing; it does not assign an exclusive time share
to String operations versus append/Id binds or mask construction.

[observed] `FrozenForms.lean` quotes the **same** 192 records, retaining the
original private parsers. `forms_eq` checks the entire inventory, including
parser functions, by kernel reflexivity. `decodeFrozen_eq` is generic.
`Parameterized.lean` abstracts the decoder before instantiation and proves
correspondence to the original searched checker; `FinalReps.lean` re-proves
both original block statements. Audit compares their stored type expressions
structurally equal. All reachable new helper definitions, generated matchers
and proofs cost **0.625 kernel seconds once** (`helper-cost2`), not once per
block. Standard axioms only.

[observed] Three interleaved pairs use the identical imported FinalReps closure.
Each decision and wrapper runs independently. Per-block totals below sum those
two kernel additions; shared helpers are reported separately above.

| [observed] Block / median of 3 | Original s | New s | Saving s | Raw tags; uptime/state |
|---|---:|---:|---:|---|
| 0043 | 2.233 | 1.799 | 0.434 | `pair1..3-0043-*`; 1: 17:47  8 users, load averages: 4.98 5.16 5.35; F: run; C: layout-populate-orch4, 3/3 jobs active<br>2: 17:47  8 users, load averages: 5.33 5.23 5.37; F: run; C: layout-populate-orch4, 3/3 jobs active<br>3: 17:47  8 users, load averages: 5.37 5.24 5.37; F: run; C: layout-populate-orch4, 3/3 jobs active |
| 0906 | 0.525 | 0.139 | 0.386 | `pair1..3-0906-*`; 1: 17:47  8 users, load averages: 5.22 5.20 5.36; F: run; C: layout-populate-orch4, 3/3 jobs active<br>2: 17:47  8 users, load averages: 5.44 5.25 5.37; F: run; C: layout-populate-orch4, 3/3 jobs active<br>3: 17:48  8 users, load averages: 5.50 5.28 5.38; F: run; C: layout-populate-orch4, 3/3 jobs active |

[observed] Decode recognition forces an Option constructor, not every decoded
instruction field. The full-field gather and complete checker rows bound that
limitation. The source checker issues three decode demands per ordinary body
word plus tail work: block 43 has 222 syntactic demands versus 148 in the decode
recognition probe; block 906 has three versus two. These are call-site demands,
not actual unfold counts. Across both complete code prefixes there are 1,449
old distinct words, 1,686 new and 1,871 in their union; a per-word table would
still have to certify its entries and is not assumed free.

[inferred] Diagnosis: **repeated fixed decoder-inventory computation across small
kernel declarations**, plus actual decoding/word access in longer blocks.
The one-word block benefits much more than the 74-word block. A frozen inventory
is a cheaper first lever than introducing a per-image decoded table.

[inferred] Lever, **1–2 lane-hours** to port the generic inventory/checker
correspondence across all 940 unchanged statements and audit/replay them.
The explicit model removes a discounted 0.32 seconds per decision, clips savings
to at most 90%, leaves the two opaque-only blocks 927/932 unchanged, retains
all wrapper/assembly costs and charges 0.65 seconds for
the measured shared helper closure. It projects **299.1 / 294.5 seconds serial
savings** on re-layout / new-dscan. Alone it changes neither critical path.
The prototype retains the original decoder in its opaque fallback; compiled
inspection finds exactly two such blocks, which the model excludes. This is a
two-representative extrapolation, not a measured 940-block replacement.

**3. Quote certificates, with static metadata as a companion**

[observed] `Dead.checked_last._proof_1` is `∀ j : Fin 34, chunk (35+j.val) = true`:
2,119 words, indices 2240–4358. `source_checked_7._proof_1` covers eight chunks,
512 words, indices 3584–4095. Each proof has 385 Expr occurrences and uses
`Nat.decidableForallFin`, `of_decide_eq_true`, `Eq.refl true`.
`SDscan.static._proof_1` quantifies five stages and has only 81 occurrences.
The deadness model has 69 code/live chunks, 20 call continuations and 381,433
Expr occurrences. Static images have 6,105 words and one 309-byte pool.

| [observed] Part / raw tag | Kernel s | Peak GB | Uptime; concurrent state |
|---|---:|---:|---|
| Dead last, full (`probe-dead_last`) | 68.657 | 24.205 | 17:18  8 users, load averages: 5.88 5.79 5.32; F: run; C: layout-populate-orch1, 1/4 jobs active |
| Dead last, decode equations (`probe-dead_last_all_decode`) | 50.324 | 17.464 | 17:19  8 users, load averages: 5.58 5.59 5.28; F: run; C: layout-populate-orch2, 4/4 jobs active |
| Dead last, use masks (`probe-dead_last_all_uses`) | 14.970 | 9.616 | 17:20  8 users, load averages: 6.35 5.80 5.38; F: run; C: layout-populate-orch2, 4/4 jobs active |
| Dead last, successor masks (`probe-dead_last_all_edges`) | 25.049 | 13.110 | 17:21  8 users, load averages: 6.35 5.83 5.39; F: run; C: layout-populate-orch2, 4/4 jobs active |
| Dead chunk 60, full (`probe-dead_chunk60`) | 2.064 | 4.186 | 17:21  8 users, load averages: 6.35 5.88 5.42; F: run; C: layout-populate-orch2, 4/4 jobs active |
| Dead last with frozen forms only (negative result) (`extra-deadLast`) | 71.765 | 23.822 | 17:34  8 users, load averages: 6.03 5.89 5.72; F: run; C: layout-populate-orch4, 3/3 jobs active |
| Dead chunk 60 with frozen forms (`extra-deadChunk60`) | 1.420 | 3.842 | 17:43  8 users, load averages: 4.47 5.07 5.38; F: run; C: layout-populate-orch4, 3/3 jobs active |
| Source 7, full (`probe-source7`) | 70.396 | 25.788 | 17:21  8 users, load averages: 6.40 5.89 5.43; F: run; C: layout-populate-orch2, 4/4 jobs active |
| Source 7, decode from flattened list (`probe-source7_decode_list`) | 69.186 | 25.785 | 17:23  8 users, load averages: 6.77 6.18 5.60; F: run; C: layout-populate-orch2, 4/4 jobs active |
| Source 7, same decode from chunks (`probe-source7_decode_chunks`) | 11.711 | 7.047 | 17:24  8 users, load averages: 6.34 6.18 5.64; F: run; C: layout-populate-orch2, 4/4 jobs active |
| Source 7, reserved-instruction checks (`probe-source7_reserved`) | 1.893 | 4.267 | 17:24  8 users, load averages: 8.25 6.61 5.80; F: run; C: layout-populate-orch2, 4/4 jobs active |
| Source 7, chunk getters plus frozen forms (`extra-source7`) | 10.721 | 6.717 | 17:36  8 users, load averages: 5.88 5.84 5.71; F: run; C: layout-populate-orch4, 3/3 jobs active |
| Identical-statement source 7 decision (`source-reuse-decision`) | 11.074 | 6.717 | 17:59  8 users, load averages: 5.12 5.01 5.23; F: run; C: layout-populate-orch4, 3/3 jobs active |
| Identical-statement source 7 wrapper (`source-reuse-wrapper`) | 0.000 | 3.263 | 17:59  8 users, load averages: 5.18 5.03 5.23; F: run; C: layout-populate-orch4, 3/3 jobs active |
| Generic source-check correspondence (`bridge-source-reuse`) | 0.001 | 3.258 | 17:59  8 users, load averages: 5.25 5.04 5.24; F: run; C: layout-populate-orch4, 3/3 jobs active |
| Static all five stages (`probe-static_all`) | 65.626 | 20.903 | 17:24  8 users, load averages: 8.07 6.60 5.81; F: run; C: layout-populate-orch2, 4/4 jobs active |
| Static stage 4 (`probe-static_4`) | 15.117 | 8.981 | 17:25  8 users, load averages: 6.21 6.40 5.79; F: run; C: not sampled |
| Stage 4 CompatibleCheck (`probe-static_compatible`) | 15.103 | 8.834 | 17:26  8 users, load averages: 5.32 6.18 5.72; F: run; C: layout-populate-orch3, 0/4 jobs active |
| Stage 4 bitmap prefix (`probe-static_bitmap`) | 0.553 | 3.644 | 17:26  8 users, load averages: 4.80 6.02 5.67; F: run; C: layout-populate-orch3, 0/4 jobs active |
| Stage 4 word-length bound (`probe-static_length`) | 0.220 | 3.540 | 17:26  8 users, load averages: 4.66 5.97 5.66; F: run; C: layout-populate-orch3, 4/4 jobs active |
| Stage 4 pool placement bound (`probe-static_pools`) | 0.000 | 3.423 | 17:26  8 users, load averages: 4.66 5.97 5.66; F: run; C: layout-populate-orch3, 4/4 jobs active |
| Stage 4 placement laws (`probe-static_laws`) | 0.217 | 3.534 | 17:26  8 users, load averages: 4.77 5.97 5.66; F: run; C: layout-populate-orch3, 4/4 jobs active |
| Stage 4 pool metadata (`extra-staticPoolMeta`) | 0.233 | 3.377 | 17:34  8 users, load averages: 6.13 5.90 5.72; F: run; C: layout-populate-orch4, 3/3 jobs active |
| Stage 4 pool bytes, original (`extra-staticPoolBytes`) | 14.786 | 8.442 | 17:34  8 users, load averages: 5.96 5.85 5.70; F: run; C: layout-populate-orch4, 3/3 jobs active |
| Stage 4 pool bytes, chunk words / sequential bytes (`extra-staticPoolChunked`) | 1.391 | 3.931 | 17:34  8 users, load averages: 6.13 5.90 5.72; F: run; C: layout-populate-orch4, 3/3 jobs active |

[observed] Source 7 performs 1,966,336 flat-list element visits at source level
(Σ(index+1) for its 512 image-word lookups). Chunk getters reduce the decode
projection 69.186 → 11.711 seconds on the same words. Static pool-byte reads
have 1,874,433 image-list visits plus 47,895 source-byte-list visits; chunked
image access and sequential source bytes reduce 14.786 → 1.391 seconds.
Metadata String/name comparisons cost only 0.233 seconds here.

[observed] Freezing forms alone gives **no observed gain** for the long deadness
unit (68.657 → 71.765 s, single passes under changing concurrent load). Its
34-chunk decision already amortizes shared work differently from a one-word
block. Chunk 60 instead drops 2.064 → 1.420 seconds. No speedup for the long
unit is claimed from that fixed-inventory change.

[observed] More direct reuse exists: `Quote.source_decode_reserved` already
proves exactly the source decoding that `Dead.check` repeats, with the flat/chunk
word bridge. `DeadReuse.lean` proves `decoded`, `check_eq` and `chunk_of` through
that existing certificate; only liveness conditions remain to decide. This adds
a **real dependency on all source certificates**, retained in the projection.

| [observed] Part / raw tag | Kernel s | Peak GB | Uptime; concurrent state |
|---|---:|---:|---|
| Dead last, remaining liveness only (`dead-reuse-last`) | 24.592 | 12.935 | 17:53  8 users, load averages: 4.69 5.40 5.44; F: run; C: layout-populate-orch4, 3/3 jobs active |
| Dead first, remaining liveness only (`dead-reuse-first`) | 15.429 | 9.446 | 17:53  8 users, load averages: 5.09 5.43 5.45; F: run; C: layout-populate-orch4, 3/3 jobs active |
| Generic source-to-dead chunk bridge (`bridge-dead-chunk`) | 0.000 | 3.244 | 17:53  8 users, load averages: 5.87 5.58 5.50; F: run; C: layout-populate-orch4, 3/3 jobs active |

[observed] `SourceReuse.lean` proves the getter/decoder correspondence and an
identical-statement replacement of `source_checked_7`; audit compares its
stored type expression structurally equal. Its decision costs 11.074 seconds,
its wrapper 0.00014 seconds and its generic correspondence 0.00053 seconds.
The deadness last-region residual is 24.592 seconds; the 0.00028-second generic
chunk bridge reuses the source proof rather than recomputing it. Both reuse
proofs have only standard axioms.

[inferred] Diagnosis: repeated long **flat-list lookups** dominate source and
static certificates; deadness repeats an already-proved decode computation,
then spends real time on mask/data access across 2,490 successor edges in the
last region. String trees, distinctness and arbitrary instance-search residue
are not supported as the main cause by these splits. Decidable instances are
stored terms; elaborator instance search is not rerun by kernel replay.

[inferred] Lever, **2–3 lane-hours**: use the existing chunk-word correspondence
and sequential byte traversal; reuse the source decode certificate in deadness;
split finite universal source/dead/static checks into at-most-chunk-sized
facts so the old 68.7/63.7/61.5-second atomic units disappear. Generic composition
must preserve their statements. The model keeps all unrelated quote proofs,
charges 1 second for new quote bridges plus the shared inventory closure,
uses source/static factors 0.20/0.15, and charges a 0.40 residual deadness
factor plus 5% split overhead. The measured last-region residual ratio is 0.358;
the extra allowance covers extrapolation and lost sharing. The table below gives its exact serial/CP saving.
The source-7 port is proved with an identical statement. The static getter
variant is a diagnostic computation; neither it nor the rest of the quote
family is a completed whole-family port.

**4. Line root metadata and demand certificates**

[observed] Representatives: `root_chunk_47._proof_1` (heaviest root chunk,
4.486 s in 0b) and `demand_chunk_52._proof_1` (heaviest demand chunk, 2.756 s).
Both are 85-occurrence decide/reflexivity terms over 64 instructions.
Root/demand data use 70 outer chunks, 64 rows per full chunk; each root row
has 33 four-bit entries. `rootData` has 5,453,905 structural Expr occurrences
and `demandData` 2,037,457. These are referenced literal terms, not proof sizes.
Root chunk 47 has 91 CFG edges and 3,003 slot constraints. Demand chunk 52 has
68 CFG edges, current live-list maximum 42, and sum of current list lengths
2,074. Its contains algorithms perform 1,272 use-membership Nat comparisons,
1,924 definition-membership comparisons and 37,120 outgoing-membership
comparisons over 2,154 outgoing searches (compiled source-level counts).

| [observed] Part / raw tag | Kernel s | Peak GB | Uptime; concurrent state |
|---|---:|---:|---|
| Root 47, full (`probe-root47`) | 4.734 | 5.375 | 17:26  8 users, load averages: 4.77 5.97 5.66; F: run; C: layout-populate-orch3, 4/4 jobs active |
| Root 47, row sizes (`probe-root47_sizes`) | 0.167 | 3.521 | 17:26  8 users, load averages: 5.03 5.99 5.67; F: run; C: layout-populate-orch3, 4/4 jobs active |
| Root 47, successor/row bounds (`probe-root47_edges`) | 0.489 | 3.666 | 17:26  8 users, load averages: 5.03 5.99 5.67; F: run; C: layout-populate-orch3, 4/4 jobs active |
| Root 47, slot constraints (`probe-root47_slots`) | 4.687 | 5.363 | 17:26  8 users, load averages: 5.27 6.02 5.68; F: run; C: layout-populate-orch3, 4/4 jobs active |
| Root 47, gather all input fields bridge (`extra-rootGather`) | 1.899 | 4.100 | 17:33  8 users, load averages: 5.58 5.77 5.67; F: run; C: layout-populate-orch4, 3/3 jobs active |
| Root 47, indexed residual on literal inputs (`extra-rootResidual`) | 2.141 | 4.179 | 17:33  8 users, load averages: 5.69 5.79 5.67; F: run; C: layout-populate-orch4, 3/3 jobs active |
| Root 47, sequential row residual (`extra-rootLinear`) | 0.067 | 3.286 | 17:38  8 users, load averages: 4.89 5.48 5.59; F: run; C: layout-populate-orch4, 3/3 jobs active |
| Demand 52, full (`probe-demand52`) | 3.103 | 4.500 | 17:26  8 users, load averages: 5.33 6.02 5.68; F: run; C: layout-populate-orch3, 4/4 jobs active |
| Demand 52, decode equations (`probe-demand52_decode`) | 1.879 | 4.082 | 17:27  8 users, load averages: 5.43 6.02 5.69; F: run; C: layout-populate-orch3, 4/4 jobs active |
| Demand 52, uses (`probe-demand52_uses`) | 0.362 | 3.613 | 17:27  8 users, load averages: 5.43 6.02 5.69; F: run; C: layout-populate-orch3, 4/4 jobs active |
| Demand 52, successor conditions (`probe-demand52_edges`) | 1.219 | 3.922 | 17:27  8 users, load averages: 5.55 6.04 5.69; F: run; C: layout-populate-orch3, 4/4 jobs active |
| Demand 52, call membership (`probe-demand52_calls`) | 0.169 | 3.518 | 17:27  8 users, load averages: 5.91 6.10 5.72; F: run; C: layout-populate-orch3, 4/4 jobs active |
| Demand 52, gather all input fields bridge (`extra-demandGather`) | 0.668 | 3.593 | 17:33  8 users, load averages: 5.87 5.82 5.69; F: run; C: layout-populate-orch4, 3/3 jobs active |
| Demand 52, literal-input residual (`extra-demandResidual`) | 0.588 | 3.474 | 17:33  8 users, load averages: 5.87 5.82 5.69; F: run; C: layout-populate-orch4, 3/3 jobs active |
| Demand 52, decode with frozen inventory (`extra-demand52Decode`) | 1.352 | 3.739 | 17:38  8 users, load averages: 5.06 5.51 5.60; F: run; C: layout-populate-orch4, 3/3 jobs active |

[observed] Staging root inputs alone is insufficient: the gather bridge costs
1.899 seconds and the indexed residual 2.141 seconds. A sequential relation on
the **same literal row entries and computed transfer rows** costs 0.067 seconds;
bridge plus residual is 1.967 versus 4.734 seconds. The original 33-slot scan
has 144,144 list-get predecessor steps for its three slot reads over 91 edges,
before table/transfer work, in a strict source-level count. The linear relation
also checks both lists end together. The gathered root diagnostic omits decoded
`none` rows; the original row-size probe separately covers all 64 input rows. A generic port must handle that case and
prove size preservation/equivalence, rather than just transplant the diagnostic.

[observed] Demand staging by itself does not create a large saving: its
0.668-second gather, 0.588-second residual and 1.879-second original decode
probe overlap and approximately exhaust the original cost. Frozen-inventory
decoding costs 1.352 seconds. It is a smaller opportunity than root-row traversal.

[inferred] Diagnosis: root cost is repeated table/slot access and array-update
reduction, supported by the 31.8× indexed/linear residual comparison. Demand
splits between decode checking, table reads and numeric list membership;
there is no measured String or quadratic-distinctness problem here.

[inferred] Lever, **2–3 lane-hours**: prove a generic sequential root-row relation
corresponds to the original indexed condition, gather/check getters once, and
compose small region facts. Share the fixed decoder inventory for demand and
reuse getter facts. The model scales only the 70 root decision auxiliaries by
0.45 and 70 demand auxiliaries by 0.85, keeps literal-data definitions and
wrappers, and charges 1 second for new line bridges. It projects **162.1 seconds
new-dscan serial savings**, no re-layout savings and no critical-path change
by itself. A live-set bitset is a possible later experiment; no saving from
such a representation change is included.

**Projection across families**

[inferred] Costs below substitute only the specified decisions into 0b's original
control DAGs, preserve untouched weights/dependencies, add shared bridge nodes,
and replace large source/deadness/static units by parallel chunk/stage nodes
plus composition nodes. Reused deadness depends on `source_decode_reserved`. Generic fixed helpers
are charged once even though a populated T1 cache could already hold them.
`project.py`, `projections.json` and the two projected graph files retain all
assumptions, source graph SHA-256 hashes and resulting critical paths. This is
not a measured scheduler wall time, build time or authenticated acceptance.

| [inferred] Scenario | Re-layout sum / CP / max(CP,sum/4), s | New-dscan sum / CP / max(CP,sum/4), s |
|---|---:|---:|
| 0b control baseline | 590.9 / 36.65 / 147.7 | 2581.0 / 68.95 / 645.3 |
| Partition only | 487.2 / 2.40 / 121.8 | 2486.2 / 68.95 / 621.6 |
| Local blocks only | 291.8 / 36.65 / 73.0 | 2286.6 / 68.95 / 571.6 |
| Quote/static only | 590.9 / 36.65 / 147.7 | 2200.3 / 33.44 / 550.1 |
| Line only | 590.9 / 36.65 / 147.7 | 2418.9 / 68.95 / 604.7 |
| All four | 188.1 / 2.42 / 47.0 | 1647.6 / 29.88 / 411.9 |

| [inferred] Lever | Lane-hours | Re-layout serial / CP saving, s | New-dscan serial / CP saving, s |
|---|---:|---:|---:|
| Sequential scans + indexed-table correspondence | 2–3 | 103.7 / 34.25 | 94.8 / 0.00 |
| Freeze fixed decoder inventory once | 1–2 | 299.1 / 0.00 | 294.5 / 0.00 |
| Chunk getters + reuse decode certificate + split facts | 2–3 | 0.0 / 0.00 | 380.7 / 35.50 |
| Linear root rows + staged demand/getters | 2–3 | 0.0 / 0.00 | 162.1 / 0.00 |

[inferred] The re-layout pair costs **3–5 lane-hours**; all four cost **7–11
lane-hours**, with shared helper work counted once. CP savings are not additive:
local blocks matter mainly to serial work, partition removes the re-layout
bottleneck, and quote improvements expose another path on new-dscan.

[inferred] The re-layout model is sensitive to fixed decoder setup: removing
0.22 / 0.32 / 0.38 seconds per block decision, with the same 90% cap and other
assumptions, gives **70.4 / 47.0 / 35.6 seconds** for max(CP,sum/4). Partition
lookup-table costs remain unmeasured assumptions. Implement and replay those
two levers before claiming the 60-second gate. New-dscan remains hundreds of
kernel seconds at four workers even with the four-family changes; unrelated
quote loops, layout typing, helpers and read facts retain their measured costs.
The new-dscan point CP becomes 29.88 seconds through the unchanged
`SDscan.Split.Quote.ScanRelation.more` (28.89 seconds in that path).
Cache startup, hashing, audit, import, scheduling and build costs must be added.

**Exact commands and validation**

[observed] All Lean commands execute inside `validator-diag1k/`. `run.py` expands
every call to the guard below, records its exact argv/cwd/environment and
start/end snapshots, samples aggregate RSS, and enforces the original hard stop.
`raw/ck1k/command-ledger.json` is the complete command ledger, including failed
and interrupted trials; successful kernel results alone appear in the tables.

```sh
cd validator-diag1k
python3 generate.py
mkdir -p .lake/build/lib/lean/Diag1k
python3 run.py build-probes2 lake env lean -o .lake/build/lib/lean/Diag1k/Probes.olean Diag1k/Probes.lean
python3 queue.py
python3 run.py probe-positions_order lake env lean --run Diag1k/Measure.lean Diag1k.Probes prop Diag1k.Probes.positions_order
python3 run.py probe-b43_full lake env lean --run Diag1k/Measure.lean Diag1k.Probes prop Diag1k.Probes.b43_full
python3 run.py dead-reuse-last lake env lean --run Diag1k/Measure.lean Diag1k.DeadReuse prop Diag1k.DeadReuse.last
python3 run.py extra-rootLinear lake env lean --run Diag1k/Measure.lean Diag1k.Extra prop Diag1k.Extra.rootLinear
python3 extra-queue.py
python3 repeat.py
python3 project.py
python3 render.py
```

[observed] Own modules are compiled with `lake env lean -o`, in dependency order
Physical, Probes; LiteralMacro, Gather, Extra; FrozenForms, Parameterized,
FinalReps, FrozenProbes, DeadReuse and SourceReuse. No `lake build`
or dependency build is used. The initial manifest-format and elaboration
failures, an expected false word-equality probe, and interrupted checker-copy
experiments are preserved and excluded from successful measurements. The final
parameterized correspondence replaces the expensive copied-checker experiment.
Compiled macros and Stats only propose data/counts; every timed proposition,
bridge and representative proof is checked by the ordinary kernel.

```sh
LAKE_JOBS=1 LEAN_NUM_THREADS=1 LEAN_GUARD_GB=40 python3 /Users/ccheever/projects/laser-lanes/_orch/lean-guard.py   ../raw/ck1k/TAG.log lake env lean --run Diag1k/Measure.lean TARGET prop NAME
# Replace prop by copy for a stored declaration.
python3 run.py inspect lake env lean --run ../showcase/checking/InspectTerms.lean   Layout.Dscan.Integration.Axioms DECLARATION...
```

[observed] Final input-preservation, axiom, caps and whitespace results are
recorded in `validation.json` and the final-check logs. No commit is made;
the orchestrator owns commit/handoff decisions. This report's projections do
not assert that every proposed family replacement is implemented or accepted.

[observed] Final verification: `npm run check` passed (caps, 22/22 regression
checks, issue format, 134 LLP documents, zero reference errors/unchecked refs).
Temporary-index staged whitespace check passed. **17,136 existing
source/olean inputs retain their recorded sizes/mtimes**, and Git reports no
diff under existing validator packages. **163 guarded commands / 120
successful kernel measurements** are retained; failed/interrupted trials remain
excluded. Peak observed own process-tree RSS was **25.788 GB**, below 40 GB.
The recorded guard PIDs have exited. Node v26.11.1, Python 3.9.6.
The read-only workload observer is stopped; no own Lean process remains.
The real Git index is unchanged and no commit was made.

[observed] The successful final check used this isolated index/object store:

```sh
GIT_INDEX_FILE="$PWD/raw/ck1k/check.index" \
GIT_OBJECT_DIRECTORY="$PWD/raw/ck1k/check-objects" \
GIT_ALTERNATE_OBJECT_DIRECTORIES=/Users/ccheever/projects/laser/.git/objects \
npm run check
```
