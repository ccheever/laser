# CPU Counters: control-flow layout recovers the elapsed-time gap

**Status:** Unproved measurements; unofficial Studio B; no proofs or receipts
**Author:** Codex, lane sc-pmu
**Date:** 2026-10-27 UTC

[observed] **A cheap block-layout change closes the measured gap.** The
official Studio A record (orchestrator, after this lane) times the two
layout images against their bases and arm (c), on dev in two sessions and on
held-out in one. Source:
[2026-10-27-studio-a-pmu.md](../../bench/recorded/2026-10-27-studio-a-pmu.md).

| Image | Base, × arm (c) | Layout, × arm (c), dev | Layout, × arm (c), held-out |
|---|---:|---:|---:|
| `tables-scavenge` | 1.196–1.210 | **0.952** | **0.937** |
| `ranges-predicates` | 1.225–1.238 | **0.986–0.989** | **0.967** |

In each of the three sessions, the layout images' min–max round medians lie
entirely below arm (c)'s. The layout profile came from dev edge counts.
Held-out was never used for tuning, and it shows the same or slightly
larger gains.

[observed] **This lane's own Studio B sessions** showed the same ~20% cut
against each base (paired same-round layout/base medians 0.79–0.84). Against
clang they were less clear:

- Same-round ratios crossed 1.0 in some rounds of every session.
- Clang's own median moved 19% between sessions.
- In the process-accounting run (`raw/pmu/experiments/cycles.jsonl`),
  `ranges-predicates-trace-layout` took **1.042×** clang's cycles and
  **1.023×** its elapsed time (paired medians). `tables-scavenge-trace-layout`
  took **0.928×** and **0.940×**.

The comparison with clang therefore rests on the Studio A record. It does
not rest on these sessions, and it is closest for the table-free image.

[inferred] **Answer: a named code change closes most of the gap —
control-flow layout.** It is an isolated experimental change, not a
microarchitectural diagnosis. Reordering blocks cuts software-reconstructed
taken branches from **9.907 M to 4.623 M/call**, with only about **2%**
fewer instructions. Fewer taken branches is the most plausible reading. **No
winner counters were recorded,** so it is **not** a measured cause:

- Taken branches are not measured fetch redirections.
- The baseline counters do not show a misprediction excess large enough to
  explain the gap: about 13 k more captured misses per call than clang,
  against a cycle gap of about 2.7 M.
- The extra map bubbles account for less than half of that cycle gap.

This report does not claim a measured reduction in winner mispredictions or
map bubbles, or any particular branch-prediction mechanism.

## Boundary and governing context

[observed] Read [REGSTATE.md](REGSTATE.md), including its corrected residual
and proof-pricing paragraphs; [PARITY.md](PARITY.md), [GAP.md](GAP.md),
[V2CLANG.md](V2CLANG.md), and
[LLP 0002.003.001 §7.3](../../../../llp/0002.003.001-s4-search-record.research.md#73-what-separates-us-from-clang-registers-and-shape).
The `llp-orient` context is Compiler/measurement, with empty foundation and
the governing program in current. Constraints are
[LLP 0002.003 §3.3](../../../../llp/0002.003-validated-native-backend.rfc.md#33-the-proved-boundary-and-the-timed-boundary),
[§3.6](../../../../llp/0002.003-validated-native-backend.rfc.md#36-benchmark-discipline),
and [§11.8](../../../../llp/0002.003-validated-native-backend.rfc.md#118-s4-the-route).
No governing design document changes or skill handoff are needed.

[inferred] The assignment and implementation choices are orchestrator/lane
instructions, not independently confirmed statements by ccheever. No frozen
IR, Lean, validator package, proved image, default build, receipt, held-out
corpus input, subagent, remote command, staging operation, or commit was used.
The unchanged ordinary binaries and assemblies come from `raw/regstate/`.
The 32 explicitly authorized goldens include their existing fixture subdirectories;
no held-out corpus was used for tuning or timing.

## Collection, events and normalization

[observed] The orchestrator collected **28 successful recordings**, seven
time-sampled groups on all four images, **16:40:06–16:49:48Z**. Each uses
EL0 counting, **1 ms time sampling with user stacks**, five warmups and
**1,000 measured calls** on the same dev concatenation: **1,451,061 bytes,
259,741 tokens, zero refusals**, SHA-256
`eb0a89da0b4ae5c1847d8e9d2260e8cacfdbb8f00dab2a3fd031b54e087d470b`.
Sources: `raw/pmu/collected/{completed.jsonl,milestones.txt,workload.json}`.

[observed] The first PMI attempt fails while binding
`kdebug-counters-with-pmi-sample`, with requested samplers
`KPERF_SAMPLER_TINFO|KPERF_SAMPLER_PMC_CPU|KPERF_SAMPLER_USTACK` and an empty
configured set. Source: `collected/r1-pmi-branches-parity-ranges-record.stderr`.
The previous sandbox probes also fail to connect to DTServiceHub. No attempt
to obtain sudo, a password, or additional privileges was made. `collect.sh`,
`collect.py`, and everything under `collected/` remain unchanged.

[observed] The actual active database is
`/usr/share/kpep/cpu_100000c_2_f76c5b1a.plist`, SHA-256
`c89041eb6c843023fbb5eb49e6fdb36be7ce13ffeb379ba559dbbfdea9d9acd6`.
It exposes **136 event definitions**. The selected **26 distinct names**
exist there; `collected/active-kpep.json` retains the database and
`collected/used-events.json` retains their exact numbers and descriptions.
Earlier preparation's other candidate CPU families are not the active-family
measurement. Tools: xctrace **27.1 (27A9275)**, macOS **27.0.1 (26A434)**;
the assignment identifies the shared machine as Studio B, Apple M5 Ultra.

[observed] The seven successfully used groups are:

| Group | Events beyond `Cycles`, `Instructions` | Meaning / limitation |
|---|---|---|
| branches | `BRANCH_MISPRED_NONSPEC`, `BRANCH_COND_MISPRED_NONSPEC`, `BRANCH_INDIR_MISPRED_NONSPEC` | Total, conditional and indirect misses; subsets are not additive to the total. |
| indirect | `BRANCH_BR_INDIR_MISPRED_NONSPEC`, `BRANCH_CALL_INDIR_MISPRED_NONSPEC`, `BRANCH_RET_INDIR_MISPRED_NONSPEC` | Indirect jumps, calls and returns. |
| data | `L1D_CACHE_MISS_LD_NONSPEC`, `L1D_CACHE_MISS_ST_NONSPEC`, `ST_MEM_ORDER_VIOL_LD_NONSPEC` | Retired load/store misses and ordering violations. |
| fetch | `L1I_CACHE_MISS_DEMAND`, `MAP_DISPATCH_BUBBLE_IC`, `MAP_DISPATCH_BUBBLE_ITLB`, `FETCH_RESTART` | Demand fetch misses, cache/translation bubbles, internal fetch restarts excluding branch mispredicts. |
| dispatch | `MAP_STALL`, `MAP_STALL_DISPATCH`, `MAP_STALL_NONRECOVERY`, `MAP_DISPATCH_BUBBLE` | Map stalls/back pressure and cycles with no map input while not stalled. |
| load-wait | `LDST_UNIT_OLD_L1D_CACHE_MISS`, `LDST_UNIT_WAITING_OLD_L1D_CACHE_MISS`, `LD_UNIT_WAITING_YOUNG_L1D_CACHE_MISS` | Miss-related waiting; does not cover all L1-hit load dependencies. |
| schedule | `ARM_STALL_FRONTEND`, `ARM_STALL_BACKEND`, `SCHEDULE_EMPTY`, `SCHEDULE_UOP_ANY` | No-issue and scheduler context; overlapping counts, not a causal cycle partition. |

[observed] `counters-profile` contains **per-sample user stacks and event
arrays**. The parser resolves XML IDs/references, selects the launched PID,
uses the ToC's event order, and sums the arrays as **interval deltas**.
Values repeatedly decrease between samples, and summed instructions nearly
reproduce the independent process accounting; treating them as cumulative
counters would be incorrect. No multiplication by the 1 ms sample weight is
applied. There are **zero duplicate target counter timestamps** in all 28 runs.
Source: [analyze.py](raw/pmu/analyze.py), `analysis-r1.json`, `counters-r1.csv`.

[observed] Sampling is incomplete. Captured instructions divided by the
workload's independent process instructions range from **71.3% to 99.2%**.
Notable low-coverage runs are scheduler arm-c **71.3%**, scheduler tables
**78.9%**, indirect tables **89.7%**, and indirect parity **92.3%**. The
samples migrate among cores carrying Instruments' P/S labels. Startup and
warmup counters are not separately bracketed by this export. The tables below
therefore show **captured event sums divided by 1,000 nominal calls**, not
complete event totals for one core invocation. Missing intervals are not
zero and are not extrapolated. MPKI, IPC and cycle fractions use each
recording's own captured denominator.

## Counter tables

[observed] Branch-run counts; cycles/instructions are millions of captured
events per nominal call. Miss totals are events per nominal call. This is the
same window for every cell in a row.

| Image | M cycles | M instructions | IPC | All misses | Conditional | Indirect | MPKI | Instruction coverage |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| arm-c | 12.207 | 63.098 | 5.169 | 187,998 | 182,243 | 5,755 | 2.979 | 98.5% |
| tables-scavenge | 14.888 | 51.960 | 3.490 | 201,225 | 201,225 | 0.324 | 3.873 | 98.8% |
| ranges-predicates | 14.846 | 55.802 | 3.759 | 203,037 | 203,036 | 0.713 | 3.639 | 96.1% |
| parity-ranges | 16.708 | 77.174 | 4.619 | 211,800 | 211,799 | 0.645 | 2.744 | 98.7% |

[observed] In the separate indirect runs, clang has **5,742 indirect-jump
misses/call** and **0.293 / 0.311** call/return misses. The other images
have **0.1–0.5** indirect-jump misses and less than one call or return miss
per nominal call. Clang's indirect misses are thus associated with its
indirect jumps rather than an excess of helper-call prediction failures.
This does not identify which jump-table target was mispredicted.

[observed] Data/fetch runs, captured events per nominal call; each group
has its own window. Exact coverage and all raw integers remain in the CSV.

| Image | L1D load misses | L1D store misses | Ordering violations | L1I demand misses | IC bubbles | ITLB bubbles | Fetch restarts |
|---|---:|---:|---:|---:|---:|---:|---:|
| arm-c | 51,773 | 13,520 | 0.279 | 12.094 | 545 | 797 | 692,576 |
| tables-scavenge | 31,856 | 51,608 | 0.313 | 4.836 | 334 | 36 | 771,128 |
| ranges-predicates | 29,539 | 49,802 | 0.027 | 6.183 | 432 | 39 | 777,081 |
| parity-ranges | 42,949 | 38,331 | 13.683 | 8.929 | 595 | 50 | 819,124 |

[observed] Dispatch/scheduler runs, captured events per nominal call.
Scheduler absolute totals for arm-c and tables are especially incomplete;
the cycle-normalized fractions are the more useful context.

| Image | Map stall | Dispatch stall | Nonrecovery stall | Map input bubble | Frontend no-issue | Backend no-issue | Scheduler empty | Scheduler any issue |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| arm-c | 400,201 | 395,260 | 432,960 | 693,228 | 1,795,399 | 919,735 | 520,867 | 7,713,368 |
| tables-scavenge | 48,524 | 40,938 | 76,906 | 1,802,620 | 2,355,541 | 751,743 | 648,603 | 10,371,118 |
| ranges-predicates | 46,758 | 38,826 | 66,592 | 1,678,339 | 2,776,714 | 836,848 | 784,446 | 13,049,968 |
| parity-ranges | 315,557 | 304,045 | 340,830 | 1,572,380 | 2,796,911 | 1,125,732 | 790,800 | 14,643,167 |

[observed] Miss-wait runs, captured cycles per nominal call:

| Image | Old load/store waiting after L1D miss | No issue: old miss waiting | No issue: young load miss waiting |
|---|---:|---:|---:|
| arm-c | 47,817 | 3,599 | 163 |
| tables-scavenge | 27,804 | 1,152 | 84 |
| ranges-predicates | 26,182 | 1,139 | 81 |
| parity-ranges | 36,509 | 2,167 | 170 |

[inferred] The useful separation is **delivery versus back pressure**.
Map input bubbles are **12.04% / 11.12%** of captured cycles in the two
best images versus **5.68%** in clang. Dispatch stalls are only
**0.27% / 0.26%**, versus clang's **3.24%**. Demand I-cache misses and
IC/ITLB bubbles are tiny; old-miss waiting is **0.19% / 0.17%** versus
clang's **0.39%**. Our images have more store misses but not more measured
miss waiting. These events give no support for cache misses, memory-order
violations, or dispatch back pressure as the dominant excess. L1-hit
load dependency latency and other unmeasured mechanisms remain possible.

[observed] Coarse frontend no-issue fractions are **19.85% clang,
19.39% tables, 18.42% ranges**, not a larger fraction in our images.
Backend no-issue fractions are **10.17%, 6.19%, 5.55%**. The nominal
nonrecovery-stall count exceeds map-stall in these runs despite the
names suggesting a subset. These overlapping event definitions and partial
windows must not be subtracted or summed into a precise allocation of the
2–3 M cycle gap. The data support a delivery/layout experiment, not a
complete pipeline-stall decomposition.

## Attribution and the change it suggested

[observed] Function-level endpoint-window attribution puts **99.95% /
99.96%** of branch-run cycles in the best images' `_ir_lex_spans`; helpers
have been inlined. Clang's corresponding split is **90.04% lex_spans,
9.84% emit**. The parity reference is **66.65% scan_line, 28.48% lex_spans,
2.62% trimmed_end, 1.93% template_end**. These are assignments of whole
counter windows to the sampled leaf function, not isolated function event
counts: a 1 ms window crosses many calls and source constructs.

[observed] For block/PC mapping, temporary assembler-local labels with
exported aliases recover actual offsets for every existing block inventory.
All **four objects' text sections exactly match the original objects**;
labels add no words. The parser subtracts each sampled binary's ASLR load
address and rounds tagged frame addresses to instruction boundaries, then
uses deployed linked symbols. Old hexadecimal assembly labels are not
assumed to be current offsets. Sources: [attribute.py](raw/pmu/attribute.py),
`block-maps.json`, `attribution-r1.json`.

[observed] Representative dispatch-run sample locations are:

| Construct | Tables blocks / linked PC | Sampled cycle-window share | Interpretation |
|---|---|---:|---|
| Newline scan bounds | 3 / `0x1000438ac` | 9.93% | Byte loop; adjacent blocks load and test newline, increment and return. Clang's analogous bounds block is 11.09%. |
| Identifier bounds/classifier/hyphen/increment | 334, 335, 336, 345 / starting `0x1000447bc` | 16.16% combined | Two-load table classifier and branch to a separately placed increment. Ranges' corresponding four blocks have 17.27%. |
| Scanner whitespace/dispatch entry | 207 / `0x100044314` | 2.14% | Cursor bound, then space/tab/comment classification. |
| String/escape scan | 445, 448 | 3.36% combined | Bounds and backslash branch among loop blocks. |
| Punctuation bracket state; shared token emission | 682–695; 701 | Mapped, not isolated misses | Compare bracket bytes; emitter stores the four token words and branches back to scanner. |

[observed] Nearly identical per-window event/cycle ratios recur across hot
blocks because each sample interval covers millions of instructions. Thus
**the sampled PC is not the mispredicting or stalling instruction**. PMI
failed, and precise miss attribution remains unavailable. The evidence can
rank occupied regions and describe their branch structure, but cannot
honestly name a single expensive mispredicting branch or blame emit stores.

[observed] The existing dev block-visit counts provide a second, independent
view of branch shape. The best images execute **17.788 M branch instructions**
versus clang's **20.506 M**, but **3.520 M unconditional branches** versus
clang's **0.747 M**. CFG flow conservation resolves **every edge count** in
both best images' inlined root without an estimated edge weight. The
reconstructed root has **9.907 M taken branches**. Sources: existing
`raw/regstate/gap-*-{blocks.json,counts.txt}` and `layout-accounting.json`.
These are software execution counts, not hardware misprediction counts.

## Checked experiments and timings

[observed] **Fifteen new ordinary images** were built and checked before
timing. Each passes **310 dev files + the concatenation + 32 goldens**
against unchanged arm (c): **5,145 candidate/input span comparisons**, zero
differences or failures. Each also passes **32/32 expected golden
projections**: **480/480**. Verification hashes bind all subsequent timed
binaries. Sources: `raw/pmu/experiments/{first,ccmp,layout}-checked.json`,
`*-verify-*.log`, `*-goldens-*.log`, and `commands.jsonl`.

[observed] The tested changes are:

1. **Alignment:** `.p2align 4/5/6` at hot backward-edge targets, selected
   by at least 100,000 dev visits. Nine loop/block heads on clang, seven
   on each of our images. This produces nine images and controls both
   compiler families. No repeatable >2% win.
2. **Identifier layout:** invert the membership branch and move the
   increment block to its fallthrough path; same instruction count and
   values. Tables improves 2.98% in the first exploratory session but
   regresses 2.38% in the second; no stable standalone win.
3. **Conditional compare:** shorten the two table-free word classifiers
   with `ccmp`, preserving both result and temporary values. Alone it buys
   no >2% win. Combined with identifier layout it buys 4.10% in its sole
   exploratory session; it was not promoted over the larger layout gain.
4. **Whole-root block layout:** greedily join chains using resolved dev
   edge frequencies, place the entry chain first, then hot chains. Preserve
   all non-control operations and data ordering; complement conditional
   branches when the hot taken target becomes fallthrough; remove branches
   to the next block; add explicit jumps for displaced fallthroughs. No
   instruction scheduling, load reordering, new table, or clang lexer words.
   The planner's profile affects performance, not which transitions must
   be preserved. This produces the two retained winners.

[observed] The layout's static/dynamic accounting is:

| Image | Inverted conditions | Removed / added static branches | Dynamic instruction reduction | Taken branches before → after |
|---|---:|---:|---:|---:|
| tables-scavenge-trace-layout | 122 | 24 / 76 | 1,029,620 (1.96%) | 9,906,811 → 4,623,080 |
| ranges-predicates-trace-layout | 121 | 24 / 75 | 1,124,083 (1.94%) | 9,906,728 → 4,622,997 |

[observed] All timing uses unchanged `bench/run.mjs`, **nine rotating rounds,
50 calls/process, five warmups, batch one**. No construction, verification,
or this lane's counter run was concurrent with timing. Other users/lanes
share Studio B; substantial system noise remains. The exploratory session
including layout and all three targeted sessions are reported, including
the noisy first targeted session. Cells are medians of nine process medians.

| Session | arm-c ms | Tables base → layout ms | Gain | Ranges base → layout ms | Gain |
|---|---:|---:|---:|---:|---:|
| all-2, exploratory | 3.019 | 3.550 → 2.826 | 20.41% | 3.674 → 2.932 | 20.19% |
| final-1, noisy | 3.491 | 3.758 → 2.920 | 22.28% | 3.838 → 3.042 | 20.75% |
| final-2, reversed order | 2.989 | 3.538 → 2.806 | 20.70% | 3.613 → 2.909 | 19.48% |
| final-3, forward order | 2.921 | 3.502 → 2.765 | 21.05% | 3.566 → 2.867 | 19.60% |

[observed] Final-2 min–max process medians, ms: clang **2.917–3.101**,
tables base **3.472–3.611**, tables layout **2.782–3.098**, ranges base
**3.588–3.715**, ranges layout **2.879–3.045**. Final-3: clang
**2.871–3.040**, tables base **3.462–3.594**, tables layout **2.738–2.791**,
ranges base **3.519–3.621**, ranges layout **2.830–2.915**. Median paired
same-round layout/base ratios are **0.797 / 0.790** for tables and
**0.803 / 0.802** for ranges in these two sessions. All **423/423** timing
rows across five sessions succeed with identical output counts.

[observed] A separate rotating **45/45** process-accounting run, 100 calls
per row, also reports lower cycles. Median paired layout/base cycle ratios
are **0.814 tables / 0.853 ranges**. Against clang in the same rounds, the
layout images' paired cycle ratios are **0.928 tables / 1.042 ranges**
(orchestrator recomputation from the same file). Median process instructions/call fall
from **52.710 to 51.573 M** and **58.111 to 56.925 M**. Cycle ranges are
wide on this shared machine, so these are corroboration, not official
cycle prices or a replacement for the time-sampled PMU table. Source:
`raw/pmu/experiments/cycles.jsonl`.

## Proof layer, rerun bundle and remaining work

[inferred] Carry this change in a **post-optimization block-layout layer**,
with a checked PC/block mapping, rather than changing lexer shape. The
checker must cover entry/return correspondence, complement conditions,
explicit versus implicit fallthrough, added/deleted unconditional jumps,
NZCV preservation, relocated branch/ADR targets and unchanged literal bytes,
public memory and ABI. Profile quality need not enter the correctness
argument.

[inferred] **The price is an analogy, not a derivation.** The lane proposed
**8–20 lane-hours for the generic layer, plus 2–6 for integration.** Review
found where both bands come from (orchestrator-verified):

- 8–20 is V2PROMO.md's machine-inlining row;
- 2–6 is GAP.md's integration guess for copy elimination.

Neither prices a layout proof. A validated layout pass must cover every
input, cold edges included:

- each complemented condition;
- each removed or inserted `b`;
- fallthrough at every chain boundary;
- NZCV across moved branches;
- ADR targets after the move;
- progress across inserted and deleted jumps;
- composition with the existing theorem.

That is a generic control-flow simulation, of the kind
[SEARCH.md](../../../SEARCH.md#price-the-proof-not-just-the-speed) records
being estimated at 6 h and costing 23 h. Treat **10–26 h as a floor, with a
plausible range up to about 4× that,** until a short proof pilot prices it.

[inferred] **That is only the incremental layout price.** REGSTATE's
starting images still need their global web allocator, whole-graph cloning,
and other unpriced layers. Decision 18's **45–125 hours** prices an earlier
~1.35–1.4× image, not these bases. This measurement makes a near-1.1×
unproved target worth rerunning and pricing; it does not supply a total
proof price, a proof, a receipt, or official parity evidence.

[observed] The two winners, assemblies and objects are under
`raw/pmu/experiments/`. [winners.json](raw/pmu/winners.json) has their hashes
and one guarded Studio A timing command per row;
[rerun-winners.sh](raw/pmu/rerun-winners.sh) checks
`WINNERS.SHA256SUMS` before running them. For completeness, **all fifteen**
experimental images, including one-session or inconsistent >2% results,
have **48 pinned paths** in `experiments/SHA256SUMS` and one timing command
per row in `experiments/binaries.json`. All rerun outputs refuse existing
files or symlinks. These manifests are reproducibility data, never receipts.
Preserve/transfer ignored raw products separately from the report.

[observed] A second baseline repetition is prepared in
[collect2.sh](raw/pmu/collect2.sh) and [collect2.py](raw/pmu/collect2.py).
It takes no input, pins the original inputs/templates/binaries, records
**28 runs: seven time groups × four unchanged images × one repetition**,
in reversed group order with reversed rotated image order. It retains
**1 ms user stacks, EL0, five warmups, 1,000 calls**, skips PMI entirely,
writes only to the exclusively created **`raw/pmu/collected2/`**, and refuses
any existing file/directory/symlink there. It does not record the new winners.
A temporary mock exercises all 28 jobs, XML exports, argument refusal and
Python/shell overwrite refusal. No mock data enters either evidence directory.

[observed] The second repetition and winner hardware-counter recordings
are **not collected by this lane**. The original 28 runs plus the checked,
repeated layout experiment already answer whether a cheap change can recover
the elapsed gap; work did not block on another collection. Remaining work is
Studio A timing, winner PMU confirmation of the proposed delivery mechanism,
and proof pricing for the complete base-plus-layout route. Precise event-PC
attribution remains unavailable after the PMI failure.

## Verification and milestones

[observed] Commands actually executed in this continuation, grouped where
arguments vary; exact build/check/timing arguments are retained in
`raw/pmu/{attribution-commands.jsonl,experiments/commands.jsonl}`.

| Command / family | Result |
|---|---|
| `python3 raw/pmu/analyze.py` | Parses all 28 recordings; reconciles function sums and zero duplicate target timestamps; raw totals/coverage retained. |
| `python3 raw/pmu/attribute.py` | Four final mappings match original object text; PC/block attribution produced. Initial global-label and keep-local-label probes failed and were replaced by local labels with exported aliases. |
| `python3 raw/pmu/experiments.py align`, `identifier`, `classifier`, `layout` | 15 assembler + 15 rustc links pass. Ordinary images only. |
| `experiments.py verify --label first`; `verify ranges-predicates-ccmp ranges-predicates-ident-layout-ccmp --label ccmp`; `verify tables-scavenge-trace-layout ranges-predicates-trace-layout --label layout` | 5,145/5,145 span comparisons and 480/480 expected goldens pass before timing. |
| `experiments.py bench` sessions `first-1`, `all-2`, `final-1`, `final-2`, `final-3` (explicitly reversed order where stated) | 423/423 timing rows pass; `--unofficial`; exact arguments in command log. |
| Five binaries' `--cycles .../dev-accepted.cat 100`, nine rotating rounds | 45/45 counter rows pass; output counts match. |
| Temporary mocked `collect2.main()` plus shell/Python argument/overwrite probes | 28 unique time-only recordings and profile exports pass; no real counter evidence fabricated. |
| Guarded Studio A commands; `sh -n collect2.sh rerun-winners.sh`; `shasum -a 256 -c` for both new inventories; `check_sources.py`; `git diff --check`; `git diff --exit-code` | Pass: 15 candidate rerun commands refuse existing evidence; 48/48 candidate and 13/13 winner-bundle hashes; 17/17 original pins; 112/112 preserved export hashes; 11 source/report syntax/link/cap checks; existing tracked paths unchanged. |
| `npm run check` | Pass in **5.38 s**: 22/22 caps regressions, seven budget categories, issue format, 129 LLP docs / 4,592 references / 6,846 files, zero errors or unchecked refs. The orchestrator must rerun after adding the report; staging is forbidden here. |

[observed] Maintained-file change: this report only. New ignored sources:
`raw/pmu/{analyze.py,attribute.py,experiments.py,collect2.py,collect2.sh}`;
new ignored products are analysis/CSV/block maps, 15 images and their
assemblies/objects, check/timing/counter logs, rerun manifests and milestones.
All original tracked paths and all first-collection evidence remain unchanged.

[inferred] Additional lane choices: preserve partial sums instead of
extrapolating; attribute interval windows explicitly; use source block counts
to reconstruct exact edge frequencies; select hot alignment heads at
100,000 visits; preserve classifier temporaries; test a greedy whole-root
layout; retain all exploratory timing rows; add a third targeted session
because the first was noisy; use a separate process-counter corroboration;
and supply hashes/commands for every candidate. No proof or acceptance
decision was made.

[observed] UTC timestamps (`date -u`):

| Milestone | UTC, 2026-10-27 | Status |
|---|---|---|
| Original start | **16:22:46Z** | Original hard stop **19:22:46Z** retained. |
| Initial fallback M1 / M4 / end | **16:33:22 / 16:38:59 / 16:39:09Z** | Preserved preparation logs; collection was pending then. |
| Continuation start | **16:50:28Z** | First 28 successful recordings available. |
| M1 / M2 | **16:56:24Z** | Counters parsed; available function/block attribution completed, precise PMI attribution unavailable. |
| M3 | **17:08:32Z** | Checked and timed; layout winners bundled. |
| M4 | **17:13:50Z** | Report written; repository gate, inventories, source/link and evidence checks pass. |
| End | **17:14:12Z** | 51 min 26 s since original start; within the three-hour limit. |

[observed] M1–M4 are complete for the available evidence and bounded
experiments. The two layout winners are ready for Studio A; optional
repetition collection and winner PMU confirmation remain external follow-up.

## Review fixes

[observed] Grok 4.7 and GPT-6.1 Sol reviewed commit a565d57e blind
(`llp/reviews/0002.003.001-s4-search-record.pmu.*`).

Neither found a fidelity defect. Sol checked all 738 / 736 root blocks,
including 345 / 344 that dev never visits, and reproduced all 423 timing
rows. Grok independently confirmed the rewrite stays inside complemented
conditions, inserted and deleted `b`, and block order.

The orchestrator fixed every finding:

- **Grok, high.** "At or slightly below clang" was not established by the
  Studio B spreads, paired ratios or the cycle run. The lede now rests the
  clang comparison on the Studio A record. It reports the 1.042× cycle
  ratio for the table-free image.
- **Grok, high; Sol, generalization.** The profile was trained and timed on
  dev. The Studio A record adds held-out timing (0.937× / 0.967×).
- **Grok and Sol, medium.** The mechanism was not measured. The answer
  paragraph now says that taken branches are reconstructed, not measured
  redirections. It also says that the baseline misprediction excess and
  map bubbles do not account for the cycle gap.
- **Grok and Sol, medium.** The proof price was borrowed. Its sources are
  now named, and the band is stated as a floor, with SEARCH's 4× miss as the
  plausible upper range.
