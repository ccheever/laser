#!/usr/bin/env python3
"""[observed] Render measured rows and explicitly inferred graph projections."""
import datetime
import json
from pathlib import Path
import statistics

ROOT = Path(__file__).resolve().parent.parent
RAW = ROOT/'raw/ck1k'

def data(tag):
    return json.loads((RAW/(tag+'.json')).read_text())

observations = [json.loads(l) for l in (RAW/'other-work.jsonl').read_text().splitlines()]
external = json.loads((RAW/'external-row-context.json').read_text())
def concurrent(d):
    start = datetime.datetime.fromisoformat(d['start']['utc']).timestamp()
    near = min(observations,key=lambda o:abs(datetime.datetime.fromisoformat(o['utc']).timestamp()-start))
    delta = abs(datetime.datetime.fromisoformat(near['utc']).timestamp()-start)
    fresh = 'launch ledger; PID not sampled' if delta > 8 else near['processes'].get('s6final-fresh',{}).get('state','unavailable')
    context = external.get(d['tag'],{})
    sample = context.get('sample')
    if sample is not None:
        workers = sample['workers']
        busy = sum(w.get('job') is not None for w in workers)
        return f'F: {fresh}; C: {context["tag"]}, {busy}/{len(workers)} jobs active'
    if delta > 8:
        return 'F: launch ledger; C: cache ledger; PID sample unavailable'
    ps = near['processes']
    fresh = ps.get('s6final-fresh',{}).get('state','unavailable')
    cache = [v['state'] for k,v in ps.items() if k.startswith('cache-lean-') or k.startswith('cache-worker-')]
    counts = {s:cache.count(s) for s in set(cache)}
    desc = ', '.join(f'{n} {s}' for s,n in sorted(counts.items())) or 'not sampled'
    return f'F: {fresh}; C: {desc}'


def table(rows):
    out = ['| [observed] Part / raw tag | Kernel s | Peak GB | Uptime; concurrent state |',
           '|---|---:|---:|---|']
    for label,tag in rows:
        d=data(tag)
        assert d.get('rc') == 0 and 'kernel_s' in d,tag
        out.append(f'| {label} (`{tag}`) | {d["kernel_s"]:.3f} | {d["peak_tree_gb"]:.3f} | {d["start"]["uptime"]}; {concurrent(d)} |')
    return '\n'.join(out)+'\n'

p=json.loads((RAW/'projections.json').read_text())
parts=[]
def put(s):
    s=s.strip()
    if s.startswith('|') and not s.startswith('| [') and parts and parts[-1].startswith('|'):
        parts[-1]=parts[-1].rstrip()+'\n'+s+'\n'
    else:
        parts.append(s+'\n')

put('''# Kernel diagnosis: layout-dscan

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
''')

put('''**1. SliceG partition/permutation**

[observed] Representatives: `positions_order._proof_1` and `new_chain._proof_1`;
`blocks_positive` is an additional representation probe. Statements are the
940-element inverse-map check and
`chain Block.newStart Block.newWords 0 map.physical 4266 = true`.
The decision values have 533 and 157 Expr occurrences, applying
`of_decide_eq_true` and ending in `Eq.refl Bool true`; neither is a large stored
proof. `map.physical` is `order.toList.filterMap (blocks[·]?)`.
There are 940 blocks, 940 order entries and 940 positions. Original/new code
prefixes are 4,423/4,266 words; complete images have 6,105/5,948 words.
''')
put(table([
 ('Inverse composition, full','probe-positions_order'),
 ('Order lookup, only isSome (lazy)','probe-order_lookup'),
 ('Order lookup forcing each Nat','extra-forcedOrder'),
 ('Positions lookup forcing each Nat','extra-forcedPositions'),
 ('Sequential order.toList scan','probe-order_list'),
 ('Positive block lengths, Array.all','probe-blocks_positive'),
 ('Same positive-length check, List.all','probe-blocks_positive_list'),
 ('Physical new chain, full','probe-new_chain'),
 ('Physical-list length only (lazy)','probe-physical_size'),
 ('Full physical-list equality bridge','probe-physical_bridge'),
 ('Chain on literal physical list','probe-chain_literal')]))
put('''[observed] Merely asking whether a getter returns `some` does not force its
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
''')

put('''**2. Local blocks: heaviest and median**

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
''')
put(table([
 ('Block 43 full searched check','probe-b43_full'),
 ('Block 43 body','probe-b43_body'),
 ('Block 43 tail instruction','probe-b43_tail'),
 ('Block 43 reads forcing word values','extra-b43ForcedReads'),
 ('Block 43 decode recognition (isSome)','probe-b43_decode'),
 ('Block 43 full word/instruction gather bridge','extra-b43Gather'),
 ('Block 906 full searched check','probe-b906_full'),
 ('Block 906 tail instruction','probe-b906_tail'),
 ('Block 906 fallthrough','probe-b906_fallthrough'),
 ('Block 906 decode recognition (isSome)','probe-b906_decode'),
 ('Block 906 mask scan, generated forms','extra-mask906'),
 ('Block 906 mask scan, literal masks','extra-mask906Pinned'),
 ('192 mask-pair equality bridge','extra-masksBridge'),
 ('All reachable fixed decoder/checker helpers','helper-cost2')]))
put('''[observed] `Arm64.decode` runs `forms.findSome?`, then the selected parser.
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
''')
put('| [observed] Block / median of 3 | Original s | New s | Saving s | Raw tags; uptime/state |\n|---|---:|---:|---:|---|')
for block in ['0043','0906']:
    values={}
    for label in ['old','new']:
        values[label]=[sum(data(f'pair{i}-{block}-{label}-{kind}')['kernel_s'] for kind in ['decision','wrapper']) for i in range(1,4)]
    old=statistics.median(values['old']);new=statistics.median(values['new'])
    contexts=[]
    for i in range(1,4):
        d=data(f'pair{i}-{block}-old-decision')
        contexts.append(f'{i}: {d["start"]["uptime"]}; {concurrent(d)}')
    put(f'| {block} | {old:.3f} | {new:.3f} | {old-new:.3f} | `pair1..3-{block}-*`; '+ '<br>'.join(contexts)+' |')
put('''[observed] Decode recognition forces an Option constructor, not every decoded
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
''')

put('''**3. Quote certificates, with static metadata as a companion**

[observed] `Dead.checked_last._proof_1` is `∀ j : Fin 34, chunk (35+j.val) = true`:
2,119 words, indices 2240–4358. `source_checked_7._proof_1` covers eight chunks,
512 words, indices 3584–4095. Each proof has 385 Expr occurrences and uses
`Nat.decidableForallFin`, `of_decide_eq_true`, `Eq.refl true`.
`SDscan.static._proof_1` quantifies five stages and has only 81 occurrences.
The deadness model has 69 code/live chunks, 20 call continuations and 381,433
Expr occurrences. Static images have 6,105 words and one 309-byte pool.
''')
put(table([
 ('Dead last, full','probe-dead_last'),
 ('Dead last, decode equations','probe-dead_last_all_decode'),
 ('Dead last, use masks','probe-dead_last_all_uses'),
 ('Dead last, successor masks','probe-dead_last_all_edges'),
 ('Dead chunk 60, full','probe-dead_chunk60'),
 ('Dead last with frozen forms only (negative result)','extra-deadLast'),
 ('Dead chunk 60 with frozen forms','extra-deadChunk60'),
 ('Source 7, full','probe-source7'),
 ('Source 7, decode from flattened list','probe-source7_decode_list'),
 ('Source 7, same decode from chunks','probe-source7_decode_chunks'),
 ('Source 7, reserved-instruction checks','probe-source7_reserved'),
 ('Source 7, chunk getters plus frozen forms','extra-source7'),
 ('Identical-statement source 7 decision','source-reuse-decision'),
 ('Identical-statement source 7 wrapper','source-reuse-wrapper'),
 ('Generic source-check correspondence','bridge-source-reuse'),
 ('Static all five stages','probe-static_all'),
 ('Static stage 4','probe-static_4'),
 ('Stage 4 CompatibleCheck','probe-static_compatible'),
 ('Stage 4 bitmap prefix','probe-static_bitmap'),
 ('Stage 4 word-length bound','probe-static_length'),
 ('Stage 4 pool placement bound','probe-static_pools'),
 ('Stage 4 placement laws','probe-static_laws'),
 ('Stage 4 pool metadata','extra-staticPoolMeta'),
 ('Stage 4 pool bytes, original','extra-staticPoolBytes'),
 ('Stage 4 pool bytes, chunk words / sequential bytes','extra-staticPoolChunked')]))
put('''[observed] Source 7 performs 1,966,336 flat-list element visits at source level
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
''')
if (RAW/'dead-reuse-last.json').exists() and 'kernel_s' in data('dead-reuse-last'):
    put(table([
     ('Dead last, remaining liveness only','dead-reuse-last'),
     ('Dead first, remaining liveness only','dead-reuse-first'),
     ('Generic source-to-dead chunk bridge','bridge-dead-chunk')]))
put('''[observed] `SourceReuse.lean` proves the getter/decoder correspondence and an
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
''')

put('''**4. Line root metadata and demand certificates**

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
''')
put(table([
 ('Root 47, full','probe-root47'),
 ('Root 47, row sizes','probe-root47_sizes'),
 ('Root 47, successor/row bounds','probe-root47_edges'),
 ('Root 47, slot constraints','probe-root47_slots'),
 ('Root 47, gather all input fields bridge','extra-rootGather'),
 ('Root 47, indexed residual on literal inputs','extra-rootResidual'),
 ('Root 47, sequential row residual','extra-rootLinear'),
 ('Demand 52, full','probe-demand52'),
 ('Demand 52, decode equations','probe-demand52_decode'),
 ('Demand 52, uses','probe-demand52_uses'),
 ('Demand 52, successor conditions','probe-demand52_edges'),
 ('Demand 52, call membership','probe-demand52_calls'),
 ('Demand 52, gather all input fields bridge','extra-demandGather'),
 ('Demand 52, literal-input residual','extra-demandResidual'),
 ('Demand 52, decode with frozen inventory','extra-demand52Decode')]))
put('''[observed] Staging root inputs alone is insufficient: the gather bridge costs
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
''')

put('''**Projection across families**

[inferred] Costs below substitute only the specified decisions into 0b's original
control DAGs, preserve untouched weights/dependencies, add shared bridge nodes,
and replace large source/deadness/static units by parallel chunk/stage nodes
plus composition nodes. Reused deadness depends on `source_decode_reserved`. Generic fixed helpers
are charged once even though a populated T1 cache could already hold them.
`project.py`, `projections.json` and the two projected graph files retain all
assumptions, source graph SHA-256 hashes and resulting critical paths. This is
not a measured scheduler wall time, build time or authenticated acceptance.
''')
put('| [inferred] Scenario | Re-layout sum / CP / max(CP,sum/4), s | New-dscan sum / CP / max(CP,sum/4), s |\n|---|---:|---:|')
for k,label in [('baseline','0b control baseline'),('partition','Partition only'),('local','Local blocks only'),('quote','Quote/static only'),('line','Line only'),('combined','All four')]:
    a=p['boundaries']['layout']['scenarios'][k];b=p['boundaries']['dscan']['scenarios'][k]
    fmt=lambda x:f'{x["serial_s"]:.1f} / {x["cp_s"]:.2f} / {x["max_cp_sum_over_4_s"]:.1f}'
    put(f'| {label} | {fmt(a)} | {fmt(b)} |')
put('| [inferred] Lever | Lane-hours | Re-layout serial / CP saving, s | New-dscan serial / CP saving, s |\n|---|---:|---:|---:|')
for k,label,hours in [('partition','Sequential scans + indexed-table correspondence','2–3'),('local','Freeze fixed decoder inventory once','1–2'),('quote','Chunk getters + reuse decode certificate + split facts','2–3'),('line','Linear root rows + staged demand/getters','2–3')]:
    vals=[]
    for boundary in ['layout','dscan']:
        v=p['boundaries'][boundary]['scenarios'];a=v['baseline'];b=v[k]
        vals.append(f'{a["serial_s"]-b["serial_s"]:.1f} / {a["cp_s"]-b["cp_s"]:.2f}')
    put(f'| {label} | {hours} | {vals[0]} | {vals[1]} |')
put('''[inferred] The re-layout pair costs **3–5 lane-hours**; all four cost **7–11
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
LAKE_JOBS=1 LEAN_NUM_THREADS=1 LEAN_GUARD_GB=40 \
python3 /Users/ccheever/projects/laser-lanes/_orch/lean-guard.py \
  ../raw/ck1k/TAG.log lake env lean --run Diag1k/Measure.lean TARGET prop NAME
# Replace prop by copy for a stored declaration.
python3 run.py inspect lake env lean --run ../showcase/checking/InspectTerms.lean \
  Layout.Dscan.Integration.Axioms DECLARATION...
```

[observed] Final input-preservation, axiom, caps and whitespace results are
recorded in `validation.json` and the final-check logs. No commit is made;
the orchestrator owns commit/handoff decisions. This report's projections do
not assert that every proposed family replacement is implemented or accepted.
''')
validation_path = RAW/'validation.json'
if validation_path.exists():
    v=json.loads(validation_path.read_text())
    put(f'''[observed] Final verification: `npm run check` passed (caps, 22/22 regression
checks, issue format, 134 LLP documents, zero reference errors/unchecked refs).
Temporary-index staged whitespace check passed. **{v['preserved_source_and_olean_inputs']:,} existing
source/olean inputs retain their recorded sizes/mtimes**, and Git reports no
diff under existing validator packages. **{v['measurement_commands']} guarded commands / {v['successful_kernel_measurements']}
successful kernel measurements** are retained; failed/interrupted trials remain
excluded. Peak observed own process-tree RSS was **{v['peak_own_sampled_tree_gb']:.3f} GB**, below 40 GB.
The recorded guard PIDs have exited. Node {v['node']}, {v['python']}.
The read-only workload observer is stopped; no own Lean process remains.
The real Git index is unchanged and no commit was made.

[observed] The successful final check used this isolated index/object store:

```sh
GIT_INDEX_FILE="$PWD/raw/ck1k/check.index" \\
GIT_OBJECT_DIRECTORY="$PWD/raw/ck1k/check-objects" \\
GIT_ALTERNATE_OBJECT_DIRECTORIES=/Users/ccheever/projects/laser/.git/objects \\
npm run check
```
''')
(ROOT/'showcase/checking/KERNEL-1K.md').write_text('\n'.join(parts))
