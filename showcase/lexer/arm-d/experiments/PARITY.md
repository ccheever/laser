# Scalar parity experiment: about 1.29× clang, not parity, with a memory and throughput residual

**Status:** Unverified measurements and prospective proof pricing; no proofs
**Author:** Codex, lane sc-parity
**Date:** 2026-10-27 UTC

[observed] A cumulative scalar image reaches **1.290× / 1.250× arm (c)** in
two final interleaved sessions on shared Studio B. `loop-global` takes
**3.724 / 3.862 ms**, against clang's **2.888 / 3.090 ms**. It executes
**60,587,400 core instructions, 41.7539/input byte**, versus clang's
**64,016,356, 44.1169/byte**. The full stack before the extra global allocator
already reaches **1.302× / 1.236×**, at **73,747,233 instructions**.
Sources: `raw/parity/table-{1,2}.jsonl`, `results.json`, and the exact counters.

[inferred] **About 1.29× of arm (c), not parity.** Proving the measured
stack would certify an image near 1.29× (Studio A,
[record](../../bench/recorded/2026-10-27-studio-a-parity.md)). That is down
from the proved V2's 2.82×. No measured row removes the remaining ~0.8 ms,
so verified 1.00× parity stays a hypothesis that this experiment did not
reach. The demonstrated fixes are result/operand routing, newline predicate fusion,
indexed/shared addresses, state and descriptor reuse, direct flag branches,
and loop-invariant address caching. The expensive global allocator removes
many more copies but adds little elapsed improvement. Exact 1.00× parity
remains unmeasured. The residual is predominantly private-state/call-protocol
traffic and lower achieved instruction throughput; this experiment supplies
no evidence that replacing the front end is necessary. The canonical,
table-compatible version still needs measurement before a proof campaign.

## Boundary and construction

[observed] Context: [GAP.md](GAP.md), [SHAPE.md](SHAPE.md),
[VECTOR.md](VECTOR.md), [README.md](README.md), [SEARCH.md](../../../SEARCH.md),
[LLP 0002.003 §11.8](../../../../llp/0002.003-validated-native-backend.rfc.md#118-s4-the-route),
and [LLP 0002.003.001 §§4–6](../../../../llp/0002.003.001-s4-search-record.research.md#4-s4-result-v2-proved).
Foundation is empty. The assignment and new choices are [inferred]
(orchestrator); they are not attributed to ccheever. No proof, Lean process,
receipt, default-build change, frozen-IR change, validator-package change,
subagent, remote command, index operation or commit was used.

[observed] The unchanged `shape-all-postopt.s` and GAP controls/counters are
reused. Each new image is a sequence of opt-in assembly rewrites after our
own lowering of SHAPE's `all` program. The specification remains the frozen
S2 IR. The new files are [parity.py](parity.py),
[parity_recipes.py](parity_recipes.py), [parity_cache.py](parity_cache.py),
[parity_alloc.py](parity_alloc.py), [parity_schedule.py](parity_schedule.py),
[parity_summary.py](parity_summary.py), and this report. No existing tracked
file changed. All generated assembly, objects, binaries, counters, logs,
tables, executable equality records and hashes are in ignored `raw/parity/`.
The existing GAP Rust harness is reused, with its UNVERIFIED executable
binding. No clang-generated lexer words enter a candidate.

[observed] Only the **310 dev files**, **32 goldens**, and
`bench/raw/dev-accepted.cat` were executed. The concatenation is **1,451,061
bytes, 259,741 tokens, zero refusals**, SHA-256
`eb0a89da0b4ae5c1847d8e9d2260e8cacfdbb8f00dab2a3fd031b54e087d470b`.
Every selected ordinary/counter pair passed all these span comparisons
before timing; applicable harnesses also passed the expected golden
projections. The final set has **26 checked binaries**. Held-out inputs were
never opened. Sources: `inputs.json`, `checked.json`,
`shape-parity-*-{dev,cat,golden-spans}.log`, and `*-goldens-*.log`.

[observed] The cumulative path is:

1. `base`: unchanged all-postopt.
2. `routing`: GAP's operand routing, extended with backward result-destination
   routing when scratch/result liveness allows it, followed by dead cleanup.
3. `newline`: the matched root loop's eight-word fused scalar recipe, then
   the same routing. Construction matches original coordinates before
   routing can remove them. This is cumulative, although applied in that
   construction order to keep the match exact.
4. `addresses`: indexed source/table loads and immediate field offsets;
   one token address shared across the scanner's four output stores.
5. `state`: resolve scanner inout addresses to their actual wide root homes;
   color write-through state/descriptor caches against physical live ranges.
   Stores remain visible and calls reload live caches. Incoming parameter
   caches load at function entry. Narrow state accesses use the existing
   wide-home/zero-extension representation. This is a program-specific alias
   assumption needing proof, not a general alias theorem.
6. `flags`: propagate a Boolean's relation to current NZCV through CFG
   merges, then branch on flags. This also handles local Boolean inversions.
7. `immediates`: constant shift/arithmetic/logical operands, redundant width
   normalization, and direct W-store sources.
8. `loop-cache`: finish the state/address step where whole-function coloring
   had no spare register. Hoist immutable descriptors and table addresses
   across single-entry loop backedges; rebuild after calls when necessary.
   This includes the root newline source base and scanner identifier word
   table. Eleven loops receive a cache. Eight contain no static `bl`
   (`call_reloads: 0`), including the hot root newline loop. Three contain
   one call and rebuild their cache after it (`raw/parity/loop-cache-hoists.json`;
   `call_reloads` is a static count).

[observed] The upper-bound paths are `immediates → global → global-cache`
and the cumulative **`loop-cache → loop-global → scheduled`**. The allocator
builds function-global reaching-definition webs, coalesces copies with
interference checks, and colors 27 usable scalar registers, preserving the
root ABI and x6/x18/x29/x30. It retains the memory call protocol and has a
constructive original-color fallback. It introduces no new spills.
`global-cache` retries write-through caching after allocation. `scheduled`
moves loads before independent ALU operations within basic blocks, respecting
register/flags dependencies, memory order, control and ADR relocation.
It makes 111 load swaps. Both unsuccessful improvements remain in the table.

## Cumulative measurements

[observed] All measurements are **unofficial Studio B**, shared Apple M5
Ultra/macOS Arm64. The unchanged `bench/run.mjs` rotates nine rounds, with
50 timed calls/process, five warmups and calibrated batch one. Session two
reverses the list. Cells are medians of nine process medians, with min–max;
each ratio divides by its own session's clang median. The two final sessions
have **234/234 successful rows**, identical output counts, and `official:false`.
Source: `raw/parity/table-{1,2}.jsonl`; reconciliation: `parity_summary.py`.

[observed] Local tools: Rust 1.99.1, Apple clang 21.0.0, Node 26.11.1,
Python 3.9.6. Direct rustc builds use `-C opt-level=3 -C target-cpu=native`;
the retained clang control is GAP's ordinary `-O3` core and common harness.

| Step / binary | Core instructions | Instructions/byte | Session 1 ms [range] | /c | Session 2 ms [range] | /c |
|---|---:|---:|---:|---:|---:|---:|
| arm-c | 64,016,356 | 44.1169 | 2.888 [2.873–2.936] | 1.000× | 3.090 [2.811–3.645] | 1.000× |
| base | 145,935,366 | 100.5715 | 5.175 [5.147–5.188] | 1.792× | 5.409 [5.158–7.582] | 1.750× |
| routing | 107,786,640 | 74.2813 | 4.592 [4.569–4.677] | 1.590× | 4.914 [4.607–4.991] | 1.590× |
| newline | 94,755,005 | 65.3005 | 4.236 [4.214–4.311] | 1.467× | 4.353 [4.251–5.013] | 1.409× |
| addresses | 87,904,182 | 60.5792 | 4.133 [4.063–4.174] | 1.431× | 4.142 [4.082–4.754] | 1.340× |
| state | 84,208,557 | 58.0324 | 3.988 [3.962–4.013] | 1.381× | 4.095 [3.946–4.628] | 1.325× |
| flags | 76,486,555 | 52.7108 | 3.791 [3.749–3.840] | 1.313× | 4.127 [3.776–6.503] | 1.335× |
| immediates | 75,641,313 | 52.1283 | 3.806 [3.773–3.865] | 1.318× | 3.840 [3.771–4.920] | 1.243× |
| loop-cache | 73,747,233 | 50.8230 | 3.761 [3.734–3.824] | 1.302× | 3.819 [3.727–5.243] | 1.236× |
| global, from immediates | 63,098,369 | 43.4843 | 3.820 [3.787–3.864] | 1.323× | 4.102 [3.772–6.743] | 1.327× |
| global-cache, from global | 63,153,187 | 43.5221 | 3.776 [3.739–3.812] | 1.307× | 3.760 [3.745–4.128] | 1.217× |
| loop-global, from loop-cache | 60,587,400 | 41.7539 | 3.724 [3.708–3.831] | 1.290× | 3.862 [3.719–5.286] | 1.250× |
| scheduled, from loop-global | 60,587,400 | 41.7539 | 3.738 [3.698–3.796] | 1.294× | 3.886 [3.738–5.966] | 1.257× |

[observed] Session two has substantial shared-machine variation, including
clang's denominator. `global-cache` is fastest by its session-two median;
`loop-global` is fastest in the more stable first session and provides the
complete cumulative upper-bound path. No claim that these small differences
establish a unique winner is made. The preferred rerun candidate is
`loop-global`, alongside `loop-cache` and the other retained rows.

[observed] In the more stable first final session, routing saves **0.582 ms**
and **38.149 M instructions**. Adding newline fusion saves **0.356 ms** and
**13.032 M** more; this directly measures the overlap missing from GAP.
Addresses save **0.103 ms / 6.851 M**; state **0.145 ms / 3.696 M**; flags
**0.197 ms / 7.722 M**. Immediates remove **0.845 M** but cost **0.015 ms**;
there is no standalone elapsed win. Loop caches save **0.045 ms / 1.894 M**.
Global allocation on that full stack removes **13.160 M**, but saves only
**0.037 ms** in session one and loses **0.043 ms** in session two. Scheduling
loses **0.014 / 0.024 ms** with unchanged counts. Retrying caches after the
earlier allocator slightly increases instructions and has overlapping timing
ranges; its second-session ranking is not evidence of a repeatable win.

[observed] The final cumulative allocator row closes **63.4% / 66.7%** of
all-postopt's elapsed gap to clang. It removes **58.5%** of its instructions.
The remaining measured elapsed difference is **0.836 / 0.772 ms**.

[observed] Earlier checkpoint sessions are retained, including the noisy
ones that triggered the upper-bound work. All **612/612 timing rows** across
the four pairs of sessions pass the same bindings/count checks. The following
cells give ms for sessions 1/2; complete ranges and ratios are in `results.json`.
The last pair above includes every final row and supplies the headline.

| Binary | M1 pair | Initial M2 pair | Initial global pair (`final-*`) |
|---|---:|---:|---:|
| arm-c | 2.932 / 2.942 | 3.008 / 2.975 | 2.910 / 2.902 |
| base | 5.196 / 5.253 | 5.435 / 5.289 | 5.203 / 5.216 |
| routing | 4.618 / 4.623 | 4.774 / 5.229 | 4.584 / 4.601 |
| newline | 4.249 / 4.295 | 4.672 / 4.336 | 4.250 / 4.263 |
| addresses | — | 4.652 / 4.292 | 4.119 / 4.131 |
| state | — | 4.610 / 4.476 | 4.018 / 4.023 |
| flags | — | 4.301 / 3.885 | 3.808 / 3.790 |
| immediates | — | 4.311 / 3.997 | 3.816 / 3.789 |
| global | — | — | 3.833 / 3.828 |

## Residual attribution after the full stack

[observed] GAP's unchanged probes count original instructions, excluding
the probes. Every counter binary passes the same comparisons as its ordinary
binary. GAP's category parser and within-block address-producer slice are
reused, with the private-frame selector set for the new image names.
The reused baseline and clang counts reproduce GAP exactly. All candidates
execute zero external core library calls on the concatenation.
Sources: `gap-*-{blocks.json,counts.txt,dynamic.json}`, `*-attribution.json`.

| Class, M instructions | Full stack | + global allocation | arm (c) | Global − c |
|---|---:|---:|---:|---:|
| Direct private-relative memory | 7.732 | 7.732 | 2.406 | +5.327 |
| Explicit address arithmetic | 2.710 | 2.710 | 0.470 | +2.241 |
| Constants/pool addresses | 2.648 | 2.648 | 2.030 | +0.617 |
| Register copies | 14.464 | 1.305 | 2.750 | −1.446 |
| Other memory | 5.687 | 5.687 | 6.120 | −0.433 |
| Compare/Boolean/branch | 33.561 | 33.561 | 39.294 | −5.733 |
| Bit/width normalization | 1.290 | 1.290 | 1.368 | −0.078 |
| Call/return | 0.142 | 0.142 | 0.486 | −0.344 |
| Other arithmetic | 5.511 | 5.511 | 9.092 | −3.580 |
| **Total** | **73.747** | **60.587** | **64.016** | **−3.429** |

[observed] The complete subtraction is negative after allocation. Reporting
percentages of a positive instruction gap would therefore be misleading.
The positive bins are still **5.327 M private accesses**, **2.241 M address
operations**, and **0.617 M constants/addresses**. These bins are syntactic
instruction counts, not causal cycle shares. The unallocated full stack
still has **11.714 M more copies than clang**, almost all removable by the
measured global allocator at little elapsed gain.

[observed] Of the residual **7.732 M direct private accesses**, **2.536 M**
are original assigned-register homes, **0.993 M** buffer descriptors,
**0.219 M** inout-pointer homes, **3.704 M** other local homes (now including
resolved root state), **0.280 M** result/link slots and 20 host saves.
Original assigned-home traffic is unchanged from GAP: the allocator retains
the old call protocol. The scanner contributes **3.797 M** private accesses;
root contributes **3.368 M**. The counters identify where the remaining
traffic lives without relabeling state accesses as allocator spills.
Sources: `loop-{cache,global}-private-roles.json`.

| Compiled function | Full stack | + global allocation | arm (c) |
|---|---:|---:|---:|
| lex_spans / f_lex_spans | 24,479,858 | 22,560,581 | 54,777,735 |
| scan_line | 44,707,099 | 34,782,985 | inlined above |
| emit | 0, inlined | 0, inlined | 9,238,560 |
| trimmed_end | 2,514,966 | 1,703,108 | inlined above |
| at | 189,126 | 148,599 | inlined above |
| ident_end | 16,916 | 11,606 | inlined above |
| vendor_end | 50,027 | 45,153 | inlined above |
| frame | 94,108 | 80,664 | inlined above |
| template_end | 1,695,133 | 1,254,704 | inlined above |
| bridge | included in root | included in root | 61 |
| Other standalone functions | 0 | 0 | 0 |
| **Total** | **73,747,233** | **60,587,400** | **64,016,356** |

[observed] Scanner and root account for **57.4% / 37.2%** of the final core
instructions. Clang's root contains its scanner/helpers, so subtracting
those symbol rows would not compare equal source regions. GAP's finer clang
inline split remains applicable to this unchanged control: **38.077 M**
identified scanner work, **21.533 M** root, **4.406 M** debug-unattributed,
plus 61 bridge instructions. It is not precise enough to assign every signed
residual to source functions.

[observed] Separate rotated process-accounting sessions use GAP's existing
read-only `proc_pid_rusage` boundary around 50 warmed calls. All **108/108**
rows pass. Core software counts and median process instruction counts agree
within **0.084%** for every selected core/session. IPC below uses software
core counts divided by measured process cycles; it is an estimate including
small driver/kernel overhead, as in GAP. Sources: `cycles-{1,2}.jsonl`.

| Core | Session 1 M cycles / IPC | Session 2 M cycles / IPC |
|---|---:|---:|
| arm-c | 12.422 / 5.153 | 12.697 / 5.042 |
| base | 22.238 / 6.562 | 23.037 / 6.335 |
| immediates | 16.371 / 4.620 | 16.555 / 4.569 |
| loop-cache | 16.092 / 4.583 | 16.460 / 4.480 |
| loop-global | 15.965 / 3.795 | 16.045 / 3.776 |
| scheduled | 15.987 / 3.790 | 16.059 / 3.773 |

[inferred] The allocator has reached instruction parity, while its measured
cycle ratio is still **1.285× / 1.264×**. Removing cheap copies lowers achieved
IPC rather than proportionally lowering cycles. Dependent private-state
loads, retained call/home traffic and address chains are the plausible
remaining targets. These counters cannot distinguish latency, branch
misprediction and cache stalls per PC; no causal cycle percentage is claimed.
Neither eager predicate expansion nor fixed per-function frames establish a
fundamental lower bound here. Frame/call-state scalar replacement, more
precise call clobbers and caller/callee allocation can change that code while
retaining the frozen specification. Their additional elapsed gain is open.

## Which proof layer would carry the useful changes

[inferred] These are prospective **lane-hours**, starting from the existing
proved S4 layers and using [GAP's price table](GAP.md#which-proof-layer-could-remove-each-class)
and [SEARCH's allocation estimate](../../../SEARCH.md#price-the-proof-not-just-the-speed).
No proof hours were spent here. Ranges overlap, are not additive, and have at
least factor-two uncertainty; S3's generic simulation missed an estimate by
about 4×. A value-placement certificate must allow absent/dead scratch cells
at changed boundaries; proving isolated instruction equalities is insufficient.

| Fix and measured role | S4 proof layer | Rough lane-hours / obligation |
|---|---|---|
| General operand/result routing, largest elapsed gain | Recipe compiler for direct destinations; post-optimization for copy/dataflow reuse | **1–3 local + 2–6 integration**, GAP's range. Shared live locations/calls enter the allocation budget below. |
| Root fused newline loop | Shape refinement for redundant predicate/control removal; recipe compiler for indexed load and flag branch | **2–5 shape + 1–3 local recipes**, then shared consumer work. Preserve cursor/source checks, loop progress and exact exit state. |
| Identifier/word-test indexed load and shared four-store output address | Recipe compiler, with shape/alias facts for address reuse across stores | **1–3 local + 1–4 consumers**, GAP's range. Reuse existing encoder forms; preserve initialized outputs and ntok commit ordering. |
| Write-through state/descriptor caches and resolved inout addresses | Shape refinement for actual state aliases; post-optimization for live cache relation | **6–16 additional**, inferred from GAP's 3–6+ reusable state row plus instance/call work. Prove wide-home consistency, alias separation, incoming loads and call invalidation. |
| Backedge-invariant source/table addresses | Post-optimization with loop-valid facts, or explicit shape snapshots | **3–8**, inferred, overlapping state caching. Prove all entries initialize the cache and every call preserves or rebuilds it. |
| Direct flag branches | Recipe compiler locally; post-optimization for CFG-merge NZCV facts | **1–3 local**, plus **2–5** for generic merge/continuation integration, inferred. Check flags liveness on every predecessor. |
| Immediate operands and width cleanup | Recipe compiler | **0.75–1.5 immediates; 0.5–2 widths**, GAP/sibling prices. Bundle with useful recipes; no standalone speed win here. |
| Existing all-postopt sharing and the stronger global webs | Post-optimization/allocation checker | **28–60 conservative reusable allocation scope**, §11.8; SEARCH's earlier estimate is 14–30. These overlap the old unproved postopt prerequisite. The new global increment alone buys too little elapsed time to justify a separate campaign now. |
| Load scheduling | Post-optimization | **Zero dedicated budget** on this evidence. It did not help. |
| Exact accepted image, coverage, audit and official timing | Existing composition/acceptance layers | **2–4 integration/review**, overlapping prior totals. Keep the canonical Refines statement, contracts, ABI and frozen source pin. |

[inferred] A reasonable next experiment is the useful routing/address/flag
bundle on the already proved **table-free V2** shape, then explicit state and
loop caching. The present `all` candidate inherits SHAPE's extra identifier
tables and unproved inlining/promotion. §11.8 decision 7's canonical pool
restriction still applies. V2's existing refinements do not automatically
prove this exact changed program. Price SHAPE's **11–26 h** complete-`all`
refinement only as an overlapping historical alternative, not as work already
closed or an amount automatically chargeable again. A table-free retune must
preserve this runtime gain before committing to its acceptance proofs.

[inferred] The screen is **partly positive**. Scalar lowering of this
specification reaches about 1.29× arm (c) without a new front end or vectors.
Proving the useful rows would therefore buy roughly a 2.2× speedup over the
proved V2. It would not buy parity. A canonical pool-compatible candidate and
the final ~25–30% cycle excess are still open, and no measured row closes
that excess. Official Studio A timing is recorded
([record](../../bench/recorded/2026-10-27-studio-a-parity.md)):
`loop-global` runs at 1.289×/1.290× on dev and 1.290× on held-out, and
`loop-cache` at 1.295–1.299×. There is no measured reason to buy a new
front end or vectors to remove this residual. A bounded proof attempt should
target the reusable recipes/state facts first, with the existing one-hour
reassessment/two-hour stop rule; the global-allocation row is a bound on copy
benefit, not a promise of a further large speedup.

## Reproduction, checks and handoff

[observed] `raw/parity/binaries.json` lists **all 13 timed binaries**, their
SHA-256, and one existing-harness shell command per row for Studio A. The same
list is in `SHA256SUMS`. `rerun.sh` checks hashes and runs those row commands
against clang. **`rerun-interleaved.sh`** checks hashes and reproduces the two
full-list sessions, reversing the list for session two. Run either from the
repository root after transferring the complete `raw/parity/` bundle. These
commands omit `--unofficial` for the orchestrator's quiet Studio A run. The
current lane's own data always uses `--unofficial`.

[observed] Construction and verification commands, from the root with
`E=showcase/lexer/arm-d/experiments` and `PYTHONDONTWRITEBYTECODE=1`:

```sh
python3 $E/parity.py init
python3 $E/parity_recipes.py m1
python3 $E/parity.py build routing newline
python3 $E/parity.py verify arm-c arm-c-count base base-count routing routing-count newline newline-count
python3 $E/parity.py count arm-c base routing newline
python3 $E/parity_recipes.py addresses
python3 $E/parity_cache.py
python3 $E/parity_recipes.py flags
python3 $E/parity_recipes.py immediates
python3 $E/parity_schedule.py hoist immediates loop-cache
# For each new ordinary/counter pair, build, verify, then count before using it.
python3 $E/parity_alloc.py
python3 - <<'PY'
import sys
sys.path.insert(0, 'showcase/lexer/arm-d/experiments')
import parity_alloc, parity_cache
parity_cache.build('global', 'global-cache', False)
parity_alloc.build('loop-cache', 'loop-global')
PY
python3 $E/parity_schedule.py schedule loop-global scheduled
python3 $E/parity.py bench arm-c base routing newline addresses state flags immediates loop-cache global global-cache loop-global scheduled --label table --session 1
python3 $E/parity.py bench arm-c base routing newline addresses state flags immediates loop-cache global global-cache loop-global scheduled --label table --session 2
python3 $E/parity.py cycles arm-c base immediates loop-cache loop-global scheduled --session 1
python3 $E/parity.py cycles arm-c base immediates loop-cache loop-global scheduled --session 2
python3 $E/parity_summary.py
```

[observed] The abbreviated construction listing requires the indicated
`build NAME; verify NAME NAME-count; count NAME` after **each** construction,
before a dependent export/allocator consumes its counters. Exact sequential
assembler/rustc commands are retained in `commands.txt`. Timing outputs refuse
to overwrite existing sessions; retain them or choose another `--label`.

| Verification command / family | Result |
|---|---|
| `parity.py build NAME`, all 11 new variants | Ordinary/counter assembler and rustc builds pass; GAP accounting shim passes `-Wall -Wextra -Werror` |
| `parity.py verify arm-c arm-c-count base base-count routing routing-count newline newline-count` | All eight pass 310 dev + cat + 32 golden spans; applicable expected projections pass |
| `parity.py verify NAME NAME-count`, NAME=addresses/state/flags/immediates/global/global-cache/loop-cache/loop-global/scheduled | All nine pairs pass the same requested suite before timing; final checked set 26 binaries |
| `parity.py count NAME`, all 13 final rows | Totals and every per-function sum reconcile; baseline/clang reproduce GAP exactly; no executed external core calls |
| `parity.py bench ...`, four pairs of sessions | **612/612** successful timing rows, nine rotations, output counts and executable bindings pass |
| `parity.py cycles ... --session 1/2` | **108/108** successful process-accounting rows; counts and executable bindings pass |
| `parity_summary.py` | Every final counter binding, all timing families, categories, private roles and cycle bindings reconcile |
| `python3 showcase/lexer/arm-d/experiments/raw/parity/source_checks.py`; `git diff --check`; `git diff --exit-code --` protected paths | Six Python sources compile; seven files pass line/whitespace/link/ref checks; every tracked file unchanged. Run from the repository root. |
| `instrument.load_generated` pool/SP comparison over all eleven constructed images | Every constant-pool word equals the original all-postopt pool; no candidate core contains an SP operation. Results in `pool-stack-check.json`. |
| `shasum -a 256 -c .../raw/parity/SHA256SUMS`; `sh -n` on both rerun scripts | 13/13 binary hashes pass; both scripts pass shell syntax. |
| `npm run check` | Pass: 22/22 caps regressions, issues, 129 LLP docs / 4,523 refs / 6,762 tracked files; zero errors, 6.49 s. |

[observed] The exact separate source check is
`PYTHONDONTWRITEBYTECODE=1 python3 showcase/lexer/arm-d/experiments/raw/parity/source_checks.py`
from the repository root. New files remain untracked because staging is
forbidden in this lane. The orchestrator must rerun `npm run check` after
adding them; the separate source checks cover their present contents.

[observed] Construction failures were retained as failures: the first shared
emit match rejected an intervening dead constant; an initial shell sequence
continued into missing-binary comparisons before being replaced by `set -e`;
the first state rewrite exceeded scaled W-offset range and was changed to
the wide-home representation; the allocator's first block builder included
external call targets and was scoped to its function. An initially overly
conservative copy graph passed comparisons but retained copy interference;
it was corrected and rechecked before any allocator timing. A first ad hoc
private-role summary encountered an empty result list; the final summarizer
uses GAP's temporary-slot fallback. No failed/missing binary was timed.

[inferred] Choices beyond the brief: backward destination routing; a matched
shared scanner payload; write-through caches with explicit root-state aliases;
single-entry invariant caching after initial coloring ran out of registers;
27-color web allocation with dynamic copy weights; retaining two allocator
branches and a conservative scheduler; GAP's nine-round/50-call convention;
separate cycle sessions; prices above. No proof or acceptance decision was made.
All requested experiment work is complete. Open work is official Studio A
timing, canonical table-free retuning, and any future proof/true-parity work.

[observed] UTC wall-clock milestones (`date -u`; detailed driver stamps in
`raw/parity/milestones.txt`), 2026-10-27:

| Milestone | UTC |
|---|---|
| Start | **06:21:15** |
| M1: combined routing/newline checked and timed | **06:24:33** |
| M2: initial full stack checked and timed | **06:33:02** |
| M3: first global upper bound checked and timed | **06:37:53** |
| Final M2/M3: loop caches, global allocation and scheduling checked/timed | **06:42:55** |
| Attribution and process-accounting sessions complete | **06:43:41** |
| M4: attribution, report and `npm run check` complete | **06:54:06** |

[observed] The hard deadline is **13:21:15 UTC**. End time follows below;
all requested experiment work is complete before the deadline.

[observed] End: **2026-10-27T06:54:54Z**; elapsed **33.65 minutes**.
