# Register-resident lexer state: a plateau near 1.2× clang

**Status:** Unproved measurements; no proofs or receipts
**Author:** Codex, lane sc-regstate
**Date:** 2026-10-27 UTC

[observed] The fastest table-bearing row, `tables-scavenge`, takes
**3.497 / 3.494 ms**, **1.204× / 1.197× arm (c)**, in two interleaved
sessions on shared Studio B. The fastest canonical-pool, table-free row,
`ranges-predicates`, takes **3.565 / 3.573 ms**, **1.227× / 1.224×**.
They execute **52,563,915 / 58,011,363 core instructions**, respectively,
against clang's **64,016,356**. Sources: `raw/regstate/final-{1,2}.jsonl`,
`results.json`, and the independently instrumented cores.

[inferred] **Answer: the plateau is about 1.2×, above about 1.2× on the
canonical table-free path; this experiment does not reach about 1.1×.**
The table-bearing minimum straddles 1.20×, so “above 1.2×” is approximate,
not a strict inequality for every row. Both paths miss the requested band.
Known compiler techniques remain untried, listed below; this is a bounded
negative measurement, not a lower bound on this IR or producer.

[observed] The experiment removes the original assigned-register homes,
local/state homes, descriptors, inout-pointer homes and executed helper
calls. Its best rows have **1.137 / 0.996 M direct private accesses**,
against clang's **2.406 M**. The residual therefore cannot honestly still
be described as PARITY's original 7.7 M home-access problem. The measured
cycle excess is about **2.5–2.8 M/call**, with lower achieved IPC and
remaining address arithmetic. Process accounting cannot identify which
PCs incur latency, misprediction, fetch or cache stalls.

## Boundary and construction

[observed] Governing context is [PARITY.md](PARITY.md),
[V2PROMO.md](V2PROMO.md), [GAP.md](GAP.md), [VECTOR.md](VECTOR.md),
[SEARCH.md](../../../SEARCH.md),
[LLP 0002.003 §11.8](../../../../llp/0002.003-validated-native-backend.rfc.md#118-s4-the-route),
and [LLP 0002.003.001 §§6–7.2](../../../../llp/0002.003.001-s4-search-record.research.md#6-s6-the-method-panel).
Foundation is empty. The assignment and implementation choices are
[inferred] (orchestrator/lane), not confirmed statements by ccheever.

[observed] The two starting assemblies and ordinary/counter binaries are
copied unchanged from `raw/parity/loop-global` and
`raw/v2promo/parity-ranges`. Their ordinary executable hashes are
`9765d12f9504faaf81d23fea534ed1da8215250169f46e0c11163c1fdbf6734f`
and `6ae69307e99aa60585fac7fd3449afd8295f1d2620b1e356fa34d2039008a2ba`.
Every candidate remains an assembly post-optimization of our own lowering.
No clang lexer words enter a candidate. No frozen IR, Lean source,
validator package, proved image, default arm (d) build, or receipt changes.
No Lean process, subagent, remote command, index operation or commit was used.

[observed] New maintained files are [regstate.py](regstate.py),
[regstate_alloc.py](regstate_alloc.py),
[regstate_chains.py](regstate_chains.py),
[regstate_summary.py](regstate_summary.py), and this report. Assemblies,
objects, binaries, source-check helper, hashes, comparison records, counters,
timings and command logs are under ignored `raw/regstate/`.

[observed] The same four requested steps are applied to both bases:

1. **State (`*-state-fixed`).** Reserve x19–x27 for the eight `State`
   fields and root `bad_col`. Resolve field aliases to the wide root homes,
   recolor the original physical-register webs, and replace those homes by
   shared registers. Scanner and root agree on that assignment; other
   helpers preserve it. Actual transitive callee clobbers and conservative
   state inputs govern cleanup. Public observations use the current register
   values. Original host saves/restores remain separate from the allocator;
   an incoming value that merges with a loop-carried web gets an explicit
   entry copy. New spills stay inside the existing 25,904-byte private region.
2. **Locals (`*-locals`).** Recursively inline exact lowered helper bodies
   into root, relocating branches/ADRs and replacing returns by their caller
   continuations. Omit each clone's private link save/reload. All executed
   helper calls disappear. Scalar-replace ordinary locals, evaluation/result
   cells and original assigned-register homes using reaching-definition
   webs, interference coloring and explicit spills. The first allocator
   reserves three scratch registers and keeps the nine state registers fixed.
3. **Buffers (`*-buffers`).** Apply the same replacement to buffer
   descriptors and inout-pointer homes. Descriptor bases become ordinary
   live register values. Address-taken cells remain excluded. Old spills
   remain visible, making the register-pressure cost measurable.
4. **Chains (`*-chains`).** Retry indexed addressing, immediate/flag
   cleanup, single-entry invariant address hoisting and conservative local
   load scheduling. Static counts are 7/10 indexed folds, 8/0 immediate
   changes, and 142/155 load swaps for tables/ranges. Hoists include cold
   retained functions; their static counts are not dynamic gains.

[observed] `parity-ranges` starts from PARITY's **loop-cache**, not its
global-coloring row: it retains **13.827 M copies**, against loop-global's
**1.305 M**. Step one's required recoloring also removes many of those
copies. Its entire instruction reduction is therefore not attributable
solely to state replacement. The same pass runs on both exact starting bases.

[observed] The full stack missed 1.15× at M2. The bounded extension was:

5. **Flexible placement (`*-flex`).** After inlining removes calls, stop
   reserving the nine state registers for the whole function. Allocate their
   actual webs together with locals, re-promote actual spills, discard dead
   non-address-taken private stores, and use measured block weights. State
   values remain live in their allocated locations; dead state webs release
   their registers. The palette initially has 24 colors plus three scratch.
6. **Scratch scavenging (`*-scavenge`).** Use all 27 existing usable colors.
   At a spill instruction, choose dead registers as scratch; if needed, save
   and restore a resident register that is not an operand. Re-promote earlier
   spills and color again. This is actual spilling, not a relabeling of
   original homes as spills.
7. **Addresses (`*-addresses`).** Local value numbering and shifted ADD
   recipes shorten `lsl; add` chains. There are 51/50 static shifted adds
   and 15/23 common expressions. No new pool is introduced.
8. **ASCII alternatives (ranges only).** At four exact table-removal
   diamonds, use `(byte | 32) - 97 <= 25`, digit and underscore tests.
   `ranges-predicates` computes membership without branches;
   `ranges-casefold` short-circuits the word tests. Both start from
   `ranges-addresses`; these are alternatives, not cumulative with each
   other. The same matcher finds zero sites on the table-bearing path.
   Its checked no-op binary was not timed.
9. **Scheduling (`*-schedule`).** A final dependency DAG respects register
   and flag RAW/WAR/WAW edges, overlapping private cells, and other-memory
   stores. Private and other regions are disjoint in this instance: root
   has no calls or materialized x6-derived pointers. A four-cycle load
   priority moves 298/293 instructions. Tables starts from `tables-addresses`;
   ranges starts from `ranges-casefold`. This is a scheduling heuristic,
   not a measured instruction-latency claim.

## Checked cumulative measurements

[observed] Only the **310 dev files**, dev concatenation and **32 goldens**
were executed. The concatenation has **1,451,061 bytes, 259,741 tokens,
zero refusals**, SHA-256
`eb0a89da0b4ae5c1847d8e9d2260e8cacfdbb8f00dab2a3fd031b54e087d470b`.
Every ordinary/counter binary underlying the final table passed all **343
span comparisons before timing**; applicable harnesses also passed the 32
expected golden projections. There are **42 named timed ordinary/counter
binaries** and **44 named checked binaries**, including the untimed no-op.
`checked.json` binds each accepted check to its current executable hash.
Held-out corpus inputs were not opened.

[observed] All timings are **unofficial shared Studio B**, Apple M5 Ultra,
macOS Arm64. The unchanged `bench/run.mjs` rotates nine rounds, 50 timed
calls/process, five warmups and batch one. Session two reverses the list.
Cells are medians of nine process medians with min–max; each ratio uses its
own session's control. Final sessions ran **15:35:28–15:36:11Z** and
**15:36:11–15:36:54Z**, with **378/378 successful rows** and identical output
counts. No construction, verification or counter workload ran concurrently.
Tools and build flags are PARITY's: Rust 1.99.1, clang 21.0.0, Node 26.11.1,
Python 3.9.6; `rustc -C opt-level=3 -C target-cpu=native` and the retained
ordinary arm-(c) `clang -O3` control. Current tool version queries match those
versions. The machine identity follows the assignment/PARITY record; a direct
`sysctl` CPU-brand query was denied by the sandbox.

| Binary | Core instructions | Insns/byte | Session 1 ms [range] | /c | /loop-global | Session 2 ms [range] | /c | /loop-global |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| arm-c | 64,016,356 | 44.1169 | 2.904 [2.869–3.002] | 1.000× | 0.774× | 2.918 [2.856–3.000] | 1.000× | 0.782× |
| loop-global | 60,587,400 | 41.7539 | 3.753 [3.703–3.848] | 1.292× | 1.000× | 3.733 [3.695–3.756] | 1.279× | 1.000× |
| parity-ranges | 78,167,029 | 53.8689 | 3.960 [3.928–4.023] | 1.363× | 1.055× | 3.972 [3.935–4.010] | 1.361× | 1.064× |
| tables-state-fixed | 61,144,266 | 42.1376 | 3.693 [3.671–3.814] | 1.272× | 0.984× | 3.756 [3.679–3.817] | 1.287× | 1.006× |
| ranges-state-fixed | 66,717,666 | 45.9785 | 3.911 [3.891–3.958] | 1.346× | 1.042× | 3.898 [3.882–3.937] | 1.336× | 1.044× |
| tables-locals | 61,635,018 | 42.4758 | 3.641 [3.614–3.690] | 1.254× | 0.970× | 3.635 [3.615–3.651] | 1.246× | 0.974× |
| ranges-locals | 67,632,888 | 46.6093 | 3.868 [3.797–3.936] | 1.332× | 1.031× | 3.859 [3.819–3.916] | 1.322× | 1.034× |
| tables-buffers | 59,769,928 | 41.1905 | 3.626 [3.588–3.692] | 1.248× | 0.966× | 3.621 [3.590–3.646] | 1.241× | 0.970× |
| ranges-buffers | 65,857,869 | 45.3860 | 3.846 [3.836–3.874] | 1.324× | 1.025× | 3.842 [3.803–3.895] | 1.317× | 1.029× |
| tables-chains | 59,788,106 | 41.2030 | 3.625 [3.601–3.655] | 1.248× | 0.966× | 3.633 [3.606–3.660] | 1.245× | 0.973× |
| ranges-chains | 65,816,162 | 45.3573 | 3.850 [3.797–4.005] | 1.326× | 1.026× | 3.825 [3.800–3.879] | 1.311× | 1.025× |
| tables-flex | 53,990,074 | 37.2073 | 3.532 [3.456–3.584] | 1.216× | 0.941× | 3.511 [3.461–3.576] | 1.203× | 0.940× |
| ranges-flex | 59,242,362 | 40.8269 | 3.790 [3.752–3.827] | 1.305× | 1.010× | 3.818 [3.790–3.839] | 1.308× | 1.023× |
| tables-scavenge | 52,563,915 | 36.2245 | 3.497 [3.424–3.570] | 1.204× | 0.932× | 3.494 [3.467–3.541] | 1.197× | 0.936× |
| ranges-scavenge | 57,583,604 | 39.6838 | 3.755 [3.709–3.800] | 1.293× | 1.001× | 3.741 [3.714–3.783] | 1.282× | 1.002× |
| tables-addresses | 51,753,475 | 35.6660 | 3.533 [3.476–3.643] | 1.217× | 0.942× | 3.518 [3.492–3.558] | 1.205× | 0.942× |
| ranges-addresses | 56,772,664 | 39.1249 | 3.762 [3.699–3.828] | 1.295× | 1.003× | 3.754 [3.707–3.839] | 1.286× | 1.006× |
| ranges-predicates | 58,011,363 | 39.9786 | 3.565 [3.542–3.648] | 1.227× | 0.950× | 3.573 [3.526–3.595] | 1.224× | 0.957× |
| ranges-casefold | 54,664,477 | 37.6721 | 3.685 [3.639–3.749] | 1.269× | 0.982× | 3.649 [3.623–3.682] | 1.250× | 0.977× |
| tables-schedule | 51,753,475 | 35.6660 | 3.515 [3.475–3.559] | 1.210× | 0.937× | 3.542 [3.501–3.551] | 1.214× | 0.949× |
| ranges-schedule | 54,664,477 | 37.6721 | 3.696 [3.645–3.742] | 1.273× | 0.985× | 3.676 [3.645–3.735] | 1.260× | 0.985× |

[observed] What the steps bought, using the final paired sessions:

| Comparison | Instructions removed, tables / ranges | Elapsed reduction %, tables S1 / S2 | Elapsed reduction %, ranges S1 / S2 |
|---|---:|---:|---:|
| State + required recoloring | -556,866 / +11,449,363 | +1.58 / -0.63 | +1.25 / +1.86 |
| Locals + exact-body inlining | -490,752 / -915,222 | +1.41 / +3.23 | +1.08 / +1.02 |
| Descriptors and pointers | +1,865,090 / +1,775,019 | +0.42 / +0.37 | +0.58 / +0.42 |
| First chain pass | -18,178 / +41,707 | +0.02 / -0.32 | -0.10 / +0.46 |
| Flexible state/local placement | +5,798,032 / +6,573,800 | +2.55 / +3.37 | +1.57 / +0.18 |
| Scratch scavenging | +1,426,159 / +1,658,758 | +0.99 / +0.46 | +0.91 / +2.01 |
| Shifted addresses/CSE | +810,440 / +810,940 | -1.02 / -0.66 | -0.19 / -0.33 |

[observed] State alone has no repeatable cycle benefit on the table-bearing
base. Locals remove the old call protocol but their replacement spills
initially increase private traffic. Buffer promotion removes another
**1.865 / 1.775 M instructions**, with modest elapsed benefit. The first
chains row adds **18,178 instructions** on tables and removes **41,707** on
ranges; its small elapsed differences do not establish a useful winner.
Releasing fixed state registers removes most of the replacement spill
traffic. Scavenging removes another **1.426 / 1.659 M instructions**.

[observed] The shifted-address row removes **810,440 / 810,940 instructions**
yet is slightly slower by both session medians on both paths. Scheduling
does not improve the preferred rows. The fully branchless range row adds
**1.239 M instructions** over `ranges-addresses` but saves **5.25% / 4.81%**
elapsed time. Short-circuit case folding executes fewer instructions than
that row but takes longer. These unsuccessful/alternative rows are retained.
Small adjacent differences with overlapping ranges are not unique-winner
claims; the rerun bundle retains all rows.

[observed] Earlier sessions remain in `m1-{1,2}`, `table-{1,2}` (M2),
and `extra-{1,2}.jsonl`. Across all four timing pairs there are **792/792
successful rows**. M1 was noisier: arm (c) was 3.228 / 2.975 ms, and
loop-global 3.901 / 3.775 ms. The final full-list pair supplies the headline.

## IPC and the source of the gain

[observed] GAP's unchanged software probes count original instructions,
excluding probes. Totals reconcile per function; all post-inlining executed
work is in root and all candidates execute zero external core calls.
Separate rotated accounting sessions bracket 50 warmed calls with read-only
`proc_pid_rusage`. Final sessions have **378/378 successful rows**. Median
process instruction counts agree with independent software counts within
**0.011%** for every row/session. IPC below divides software core counts by
median process cycles/call; it includes the small driver/kernel overhead.
Sources: `gap-*-{blocks.json,counts.txt,dynamic.json}`, `cycles-{1,2}.jsonl`.

| Binary | Session 1 M cycles / IPC | Session 2 M cycles / IPC |
|---|---:|---:|
| arm-c | 12.482 / 5.129 | 12.471 / 5.133 |
| loop-global | 15.946 / 3.800 | 15.971 / 3.794 |
| parity-ranges | 16.969 / 4.607 | 16.995 / 4.599 |
| tables-state-fixed | 15.969 / 3.829 | 15.944 / 3.835 |
| ranges-state-fixed | 16.737 / 3.986 | 16.785 / 3.975 |
| tables-locals | 15.673 / 3.933 | 15.602 / 3.950 |
| ranges-locals | 16.532 / 4.091 | 16.520 / 4.094 |
| tables-buffers | 15.555 / 3.843 | 15.555 / 3.842 |
| ranges-buffers | 16.531 / 3.984 | 16.527 / 3.985 |
| tables-chains | 15.577 / 3.838 | 15.532 / 3.849 |
| ranges-chains | 16.555 / 3.976 | 16.510 / 3.986 |
| tables-flex | 15.086 / 3.579 | 15.000 / 3.599 |
| ranges-flex | 16.341 / 3.625 | 16.297 / 3.635 |
| tables-scavenge | 15.067 / 3.489 | 14.996 / 3.505 |
| ranges-scavenge | 16.021 / 3.594 | 16.001 / 3.599 |
| tables-addresses | 15.031 / 3.443 | 15.092 / 3.429 |
| ranges-addresses | 16.062 / 3.535 | 16.093 / 3.528 |
| ranges-predicates | 15.328 / 3.785 | 15.248 / 3.804 |
| ranges-casefold | 15.753 / 3.470 | 15.739 / 3.473 |
| tables-schedule | 15.051 / 3.438 | 15.050 / 3.439 |
| ranges-schedule | 15.720 / 3.477 | 15.741 / 3.473 |

[observed] Against its start, the preferred table row removes **13.24% of
instructions**, saves **6.80% / 6.39% elapsed time**, and reduces cycles by
about **5.5–6.1%**. IPC falls from about **3.80 to 3.49–3.51**. The preferred
range row removes **25.79% of instructions**, saves **9.98% / 10.05% time**,
and reduces cycles by about **9.7–10.3%**; IPC falls from about **4.60 to
3.79–3.80**. The overall gain comes from less work, not IPC parity.

[observed] The branchless range row is a useful exception: relative to
`ranges-addresses`, it executes **2.18% more instructions**, but takes
**4.6–5.2% fewer cycles** and raises IPC from **3.53–3.54 to 3.79–3.80**.
This is a measured throughput improvement. These counters do not establish
that a particular branch was mispredicted.

## Residual attribution

[observed] GAP's category parser and within-block address-producer slice
are reused. Bins count syntax, not causal cycle shares. The baseline and
clang reproduce PARITY exactly. The selected minima and the lower-instruction
table address row are shown so the address experiment's failure is visible.
Sources: `*-attribution.json`, `*-private-roles.json`, `results.json`.

| Class, M instructions | loop-global | Table minimum | Table addresses | Canonical minimum | arm (c) |
|---|---:|---:|---:|---:|---:|
| Direct private memory | 7.732 | 1.137 | 1.137 | 0.996 | 2.406 |
| Explicit address arithmetic | 2.710 | 2.669 | 1.859 | 1.843 | 0.470 |
| Constants/pool addresses | 2.648 | 1.770 | 1.770 | 1.572 | 2.030 |
| Register copies | 1.305 | 1.192 | 1.192 | 1.362 | 2.750 |
| Other memory | 5.687 | 5.687 | 5.687 | 5.041 | 6.120 |
| Compare/Boolean/branch | 33.561 | 33.561 | 33.561 | 37.408 | 39.294 |
| Bit/width normalization | 1.290 | 1.257 | 1.257 | 3.214 | 1.368 |
| Call/return | 0.142 | 0.000 | 0.000 | 0.000 | 0.486 |
| Other arithmetic | 5.511 | 5.290 | 5.290 | 6.576 | 9.092 |
| **Total** | 60.587 | 52.564 | 51.753 | 58.011 | 64.016 |

[observed] Every original assigned-register, other-local/state, descriptor
and inout-pointer home contributes **zero** direct accesses in the selected
minima. Their direct private traffic comprises **1,136,958 / 995,982 new
spill accesses**, two root link accesses and 20 host saves/restores. The
initial fixed-state full stack had **6,468,442 / 7,350,003 spill accesses**:
it moved the problem rather than eliminating it. Flexible placement and
scratch reuse remove that pressure. Remaining spill access offsets are
outside the original all-frame extent; this is checked from the counters,
not inferred solely from GAP's generic `other` label.

[observed] At the table minimum, the only positive instruction bin against
clang is explicit address arithmetic: **+2.199 M**. In the address row that
shrinks to **+1.389 M**, with no elapsed win. At the canonical minimum,
the positive bins are **+1.373 M address operations** and **+1.845 M bit/width
operations**, including the new branchless classifier. Total instructions
are lower than clang by **11.452 M / 6.005 M**. Percentages of a positive
instruction gap would be misleading.

[observed] The remaining cycles are **2.585 / 2.525 M** above clang for
the table minimum, **2.846 / 2.777 M** for the canonical minimum. No executed
helper calls or original home protocol remain to explain them away.
IPC is about **3.5 / 3.8**, versus clang's **5.13**.

[inferred] The honest residual is **lower throughput in the remaining
scalar control/address/load graph**. It is not an established percentage of
cycles spent spilling. Explicit address arithmetic is still an excess bin
(+1.4 to +2.2 M against clang), but removing 0.81 M address instructions
(`tables-addresses`) made both session medians slightly slower. That bin is
therefore not a demonstrated cause. The one change that raised IPC was
**branch shape**: the branchless ASCII classifier executes 2.18% more
instructions but uses 4.6–5.2% fewer cycles, moving IPC from 3.53–3.54 to
3.79–3.80. No counter here measures mispredictions, so this does not show
that a branch was mispredicted. Other candidates remain:

- serial pointer/index recurrences;
- dependent source and output loads;
- code layout and fetch.

Process-wide instructions and cycles cannot distinguish them. Fewer frame
accesses and instructions than clang do not establish that the code has
clang's dependency structure. (Orchestrator correction after review; the
earlier text named address operations as the observed residual.)

[inferred] **The first follow-up is a measurement, not another pass.** Read
hardware branch-miss, fetch and cache counters on arm (c) and the two best
rows, and try block and loop alignment on both. These are the untried
experiments that bear on the counter that actually moved. Compiler
techniques also remain untried: allocation with live-range splitting and
rematerialization, scheduling before allocation with renaming, loop-carried
output pointers and stronger induction-variable reduction, a smaller
non-inlined caller/callee register ABI, loop unrolling and
profile-directed block layout. None has a measured gain here. Another front
end or vectors are not required by this evidence.

[inferred] Future proof work would need allocation-checker/live-placement
relations for webs, spills, scratch borrowing and entry/ABI values;
post-optimization relations for exact-body inlining, aliasing, clobbers,
value numbering and scheduling; and shape or local recipe refinement for
the ASCII tests and field aliases, reusing the proved wide-home representation.
**These images are not priced.** The proved route that LLP 0002.003.001
§7.2 (decision 18) prices at roughly **45–125 lane-hours** produces a
table-free image near **1.35–1.4×**: the `parity-ranges` control, timed here
at 1.36–1.37×. That route's layers are:

- IR inlining of `emit`, `ident_end` and `punct`;
- ordinary private-home promotion;
- the recipe bundle;
- integration.

The 1.22–1.23× row is that control **plus** several further unproved passes,
each outside the rows that band adds up:

- a global web allocator with 27 colors, spills, scratch borrowing and
  measured block weights;
- whole-helper-graph cloning into `lex_spans`;
- value numbering;
- list scheduling.

V2PROMO's 28–60 h allocation row explicitly excludes a global copy-web
allocator. Its 8–20 h machine-inlining row prices one helper instance. No
hour figure exists for value numbering or scheduling. A proof of this
1.22× image therefore costs **more than the 45–125 h band by an unpriced
amount**. (Orchestrator correction after review; the earlier text tied this
endpoint to the band and to those two rows.) This experiment supplies no
measured 1.1× image to price. No proof budget was spent or allocated.

## Reproduction, checks and Studio A handoff

[observed] Run from the repository root with existing PARITY/V2PROMO raw
products and the warm common harness library. Construction uses
`PYTHONDONTWRITEBYTECODE=1` and `E=showcase/lexer/arm-d/experiments`:

```sh
python3 $E/regstate.py init
python3 $E/regstate.py state loop-global tables-state-fixed
python3 $E/regstate.py state parity-ranges ranges-state-fixed
# For each prefix p=tables/ranges, construct in this order:
python3 $E/regstate.py locals $p-state-fixed $p-locals
python3 $E/regstate.py buffers $p-locals $p-buffers
python3 $E/regstate.py chains $p-buffers $p-chains
# Build, verify ordinary + counter, and count every new row before flex.
python3 $E/regstate.py flex $p-chains $p-flex
python3 $E/regstate.py scavenge $p-flex $p-scavenge
python3 $E/regstate.py addresses $p-scavenge $p-addresses
python3 $E/regstate.py predicates ranges-addresses ranges-predicates
python3 $E/regstate.py casefold ranges-addresses ranges-casefold
python3 $E/regstate.py schedule tables-addresses tables-schedule
python3 $E/regstate.py schedule ranges-casefold ranges-schedule
# After each constructor, before timing or a counter-consuming successor:
python3 $E/regstate.py build NAME
python3 $E/regstate.py verify NAME NAME-count
python3 $E/regstate.py count NAME
python3 $E/regstate_summary.py
```

[observed] `regstate_summary.NAMES` is the exact 21-row timing list. The
driver's `bench ... --label final --session 1/2` ran that list, then
`cycles ... --session 1/2`. Sessions refuse to overwrite a timing JSONL.
The original M2 accounting pair is retained as `m2-cycles-{1,2}.jsonl`;
the final pair is `cycles-{1,2}.jsonl`.

[observed] `raw/regstate/binaries.json` contains SHA-256 and **one timing
command per row**, with arm (c) and loop-global controls. `SHA256SUMS`
covers all 21 timed ordinary executables. After transferring the entire
bundle, run `sh showcase/lexer/arm-d/experiments/raw/regstate/rerun-interleaved.sh`
from the root on quiet Studio A. It checks hashes and runs
two complete interleaved sessions, reversing the list for session two.
`rerun.sh` runs the separate per-row commands. Those official rerun commands
omit `--unofficial`; all measurements in this report include it.

[observed] Verification commands/results (NAME ranges over the corresponding
rows in `regstate_summary.NAMES`; exact build subprocesses are retained in
`commands.txt`):

| Command / family | Result |
|---|---|
| `regstate.py build NAME`, 18 new timed cores plus diagnostics | Ordinary/counter clang assembler and rustc builds pass; accounting shim passes `-Wall -Wextra -Werror`. |
| Direct `bins/recolor`, `bins/tables-inline`, successful state/locals binaries with `--goldens ladder/02-lexer/fixtures` | Diagnostic controls and retained candidates pass 32/32 expected projections. Early state variants fail (27 or 24 fixtures); they remain untimed. The first full failed state comparison records 309 differing dev files and three execution failures. |
| `regstate.py verify NAME NAME-count`, including the three copied controls | All 42 named timed binaries pass 310 dev + cat + 32 golden span comparisons before timing; applicable expected projections pass 32/32. Accepted set including untimed no-op: 44 names. |
| `regstate.py count NAME`, all 21 final rows | Per-function totals reconcile; no executed external core calls; both original bases and clang reproduce their retained counts. |
| `regstate.py bench ...`, M1/M2/extra/final pairs | 792/792 successful rows; final pair 378/378, nine rotations, batch one, output counts and executable bindings pass. |
| `regstate.py cycles ... --session 1/2`, M2 and final pairs | 576/576 successful rows; final pair 378/378, positive accounting, checked counts/hashes; maximum final median instruction discrepancy 0.011%. |
| `regstate_summary.py` | All final counts, timing families, IPC and executable bindings reconcile; emits the tables and `results.json`. |
| `python3 showcase/lexer/arm-d/experiments/raw/regstate/check_artifacts.py` | 20/20 complete linked private cores equal their assembled bytes; pools unchanged (824 bytes for tables, canonical 312 for ranges); zero SP operations; every direct private access fits 25,904 bytes. Four Python files compile; all five new files pass line, whitespace, local-link and LLP-anchor checks. |
| Counter-weighted offset audit, `spill-offset-check.json` | Preferred minima: exactly 1,136,958 / 995,982 spill accesses at offsets ≥19,920; zero original homes, two link accesses and 20 host saves/restores. |
| `shasum -a 256 -c .../raw/regstate/SHA256SUMS`; `sh -n` on both rerun scripts | 21/21 executable hashes pass; both scripts pass shell syntax. |
| `git diff --check`; protected-path `git diff --exit-code -- ...`; `git status --short` | Pass; no tracked file changed, only the five requested experiment/report sources are untracked. Frozen IR, validator packages, images and default build remain unchanged. |
| `npm run check` | Pass: 22/22 caps regressions, seven budget categories, issue formatting, 129 LLP docs / 4,588 refs / 6,837 tracked files; zero errors/unchecked refs; 5.01 s initially, 4.47 s in the final run. |

[observed] Staging is forbidden in this lane. The gate sees tracked files;
the orchestrator must rerun it after adding these five files. The separate
source checks cover their current contents. No new gate or tracker was added.

[observed] Failed constructions were never timed. The first constructor
encountered a missing dead-definition graph entry. Early state versions
failed span/golden checks because incoming/loop-carried physical webs were
still pinned to newly reserved state registers. Recoloring alone passed
goldens; an exact-body inlining diagnostic also passed them. The attempt
was narrowed to those diagnostics and entry/ABI isolation; the resulting
state image passes the entire suite with calls retained. Remaining alias resolution
finds zero additional accesses on these bases. An initial symbolic ADR in
the inliner was changed to the emitter's numeric relocation convention.
The scheduler's first CLI dispatch accidentally selected the predicate
matcher and produced a checked no-op; dispatch was corrected, both scheduler
cores rebuilt/rechecked/recounted before timing. No failing expected output
was re-blessed, and no failed check was counted as success.

[inferred] Choices beyond the brief: assembly-level exact-body inlining;
nine globally shared state registers; explicit entry copies and ABI isolation;
the initial 24-color palette and later 27-color scavenging; whole-web spilling
inside the unchanged private region; interval weights initially and measured
weights in the extension; dead-private-store liveness and re-promotion;
local shifted-ADD/CSE recipes; two ASCII alternatives; and the final
four-cycle-priority scheduler. These are reversible experiment choices,
not new compiler policy. True non-inlined register argument passing and
live-range splitting were not measured.

## Milestones and completion

[observed] UTC wall-clock stamps (`date -u` at start/M1/M2 and final
milestones; driver records in `raw/regstate/milestones.txt`), 2026-10-27:

| Milestone | UTC |
|---|---|
| Start | 2026-10-27T15:13:19Z |
| M1: state on both bases checked/timed | 2026-10-27T15:24:41Z |
| M2: full four-step stack checked/timed | 2026-10-27T15:26:55Z |
| Final full-list timing / tuning stopped | 2026-10-27T15:36:54Z |
| Final IPC sessions complete | 2026-10-27T15:38:14Z |
| M3: attribution, report and final npm check complete | 2026-10-27T15:44:35Z |
| End | 2026-10-27T15:45:20Z |

[observed] The bounded counter-directed extension began at **15:27:46Z**;
its one-hour limit was **16:26:55Z**, measured from M2. Tuning and all final
timing finished at **15:36:54Z**, within ten minutes of M2. The hard
four-hour deadline is **19:13:19Z**. All requested measurement, attribution,
handoff and reporting work is complete. Official Studio A reproduction and
the untried techniques above remain open; this lane claims no accepted
image, theorem, receipt or 1.1× result.

[observed] End: **2026-10-27T15:45:20Z**; elapsed **32.02 minutes**.
