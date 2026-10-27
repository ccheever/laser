# V2 promotion and inlining: about 1.6–1.7× arm (c), with a lowering residual

**Status:** Unproved prototypes and prospective proof prices; no receipts
**Author:** Codex, lane sc-v2promo
**Date:** 2026-10-27 UTC

[observed] On shared Studio B, ordinary private-home promotion and hot-helper
inlining take V2RETUNE's final stack from **122.730 M to 102.129 M core
instructions**, and from **6.526 / 6.286 ms to 5.112 / 5.178 ms**. Reapplying
the useful recipes gives **5.015 / 5.045 ms**, or **1.718× / 1.679× arm (c)**.
A separate extension that also reuses caller-save and inlined formal/result
homes reaches **4.877 / 4.781 ms**, or **1.671× / 1.591×**. That extension plus
the recipe rerun executes **92.233 M instructions** and takes
**4.762 / 5.119 ms**, or **1.632× / 1.703×**. Sources:
`raw/v2promo/table-{1,2}.jsonl`, `results.json`, `gap-*-dynamic.json`.

[observed] **Studio A** ([record](../../bench/recorded/2026-10-27-studio-a-v2promo.md))
gives the following, relative to arm (c):

| Image | Dev | Held-out |
|---|---:|---:|
| `final-state` | 1.602–1.610× | 1.604× |
| `parity-ranges` (table-free PARITY control) | 1.368–1.369× | 1.368× |

[inferred] **The measured V2 route buys about 1.6× arm (c), not ~1.3×.**
Two blind reviews (LLP 0002.003.001 §7.2) note that this is not a ceiling
for a V2-based route. The promotion here missed scan_line's hot homes,
about 6.7 M accesses, and the inliner keeps dead cloned-emit pointer
stores, about 1.3 M.
The final two rows have overlapping, noisy timing ranges; neither establishes
a unique winner. The conservative planning price for the complete measured
promotion/inlining/recipe route is **60–135 additional lane-hours**, with
substantial upward-tail uncertainty. No proof budget is allocated here.

[observed] A useful diagnostic is faster: removing both identifier tables
from the existing PARITY control, replacing their four lookup sites with
scalar range tests, gives **1.374× / 1.342× arm (c)** with the original pool.
This is a table-free, canonical-pool **counterfactual on PARITY's existing
shape/allocation**, not the result of applying the requested transformations
to the V2 starting words. It is not claimed as the V2 endpoint. Its small
penalty shows that tables do not explain most of this lane's remaining gap.

## Boundary and construction

[observed] Governing context is [LLP 0002.003 §11.8](../../../../llp/0002.003-validated-native-backend.rfc.md#118-s4-the-route),
[LLP 0002.003.001 §§7–7.1](../../../../llp/0002.003.001-s4-search-record.research.md#7-the-unproved-parity-screen),
[V2RETUNE.md](V2RETUNE.md), [PARITY.md](PARITY.md), [GAP.md](GAP.md),
[SHAPE.md](SHAPE.md), and [SEARCH.md](../../../SEARCH.md). Foundation is
empty. The brief and this lane's choices are [inferred] (orchestrator/lane),
not statements confirmed by ccheever. No policy, proof or default-build
change is proposed.

[observed] The start is the exact `raw/v2retune/gap-loop-cache.s` and ordinary
binary, **6,665 code words**, complete image SHA-256
`db2f7b39e8e631751d6c7865cddb959776ce5fe014ef2fa9ccf54543e792031d`.
The V2 control retains the proved pin
`f2821ad4d1a0ba8bc2c304db3b90a34c610c00fdf5e5c9f6ee9ae92b56d7c7cf`.
Frame metadata comes from V2RETUNE's retained `v2-frames.json`; it supplies
names and offsets, not replacement instruction words. The private frame
extent remains **25,904 bytes**. All constructed candidates retain exactly
V2's **309 pool bytes and three padding bytes**. The existing PARITY control
alone retains its old tables; no new table is constructed.

[observed] [v2promo.py](v2promo.py) reuses `v2retune.py`,
`v2retune_recipes.py`, `parity*.py`, `promote.py`, and `shape.py`'s comparison
path. Construction is:

1. **cleanup:** a control for the common twelve-pass private-memory
   forwarding/dead/branch cleanup and operand/result routing. V2RETUNE's
   final stack had not exhausted this private-memory forwarding. Keeping this
   row prevents attributing its entire gain to either promotion or inlining.
2. **promote:** `promote.allocate` over V2's exported homes/temporaries,
   then that cleanup. It promotes **938/991** candidate slots, replaces
   **2,183 static accesses**, and adds **four static call-spill words**.
   It excludes address-taken and originally register-assigned homes, as the
   earlier `all-postopt` promotion did.
3. **inline:** clone the exact lowered `emit`, `ident_end` and `punct`
   bodies at **nine static sites**: six root emits and one scanner site for
   each helper. Relocate internal branches; replace returns with the caller
   continuation; omit each clone's link save/reload. Existing argument
   snapshots, private offsets, nested calls and caller-save protocol remain
   initially. Apply the common cleanup. `inline-trimmed` also clones the
   single root `trimmed_end` site.
4. **combined:** inline first, then ordinary promotion, so allocation sees
   the expanded control flow. This promotes **940/991** slots, replaces
   **1,448 static accesses**, and adds no call-spill words. These statistics
   are local to the already-cleaned inline input.
5. **combined-state:** rerun the useful rows over `combined`. Newly exposed
   sites include **35** root/scanner state aliases from cloned emit,
   **63** indexed-address folds and **107** flag branches. State aliases
   propagate across CFG joins and include materialized root addresses.
   Existing write-through descriptor/state caches and loop hoisting are
   retried with V2 frames; five further loop hoists are found. New immediate
   sites number zero. The root newline fusion is retained, and cloned emit inherits the
   shared four-store address, so their old exact matchers are not applied
   a second time.
6. **call-homes:** a separately reported extension over `combined`, in
   [v2promo_alloc.py](v2promo_alloc.py). Function-local interference coloring
   can also reuse original assigned-register save homes and inlined
   formal/result homes. It initializes incoming cached values, keeps
   address-taken cells and remaining callees' transitive memory footprints,
   preserves outgoing result slots, and spills live promoted values across
   remaining calls. This is broader than the original promotion ablation.
7. **final-state:** rerun the same useful rows over `call-homes`, including
   the extended state aliases. It is the last checked V2-derived stack,
   **3,967 code words / 4,045 total words**, complete image SHA-256
   `75215c914da7fc318748a82f3acd5f6d93d56189ed8f2f22da3ebba711857bda`.

[inferred] **Inlining level:** assembly was chosen to retain V2RETUNE's
exact starting recipe/cache stack and permit one-factor ablations without
regenerating IR, allocation or Lean products. It makes no use of clang lexer
words. The cost of that choice is visible: preserving the old home protocol
leaves traffic that SHAPE's IR cloning, local renaming and cleanup avoided.
The proof would be an interprocedural **machine post-optimization** refinement,
not an already-covered V2 IR shape refinement. An IR inliner remains a
plausible better engineering route, but its compiled V2 endpoint was not
measured here.

## Checked, interleaved measurements

[observed] Only **310 dev files**, the dev concatenation, and **32 goldens**
were used. The concatenation is **1,451,061 bytes, 259,741 tokens, zero
refusals**, SHA-256
`eb0a89da0b4ae5c1847d8e9d2260e8cacfdbb8f00dab2a3fd031b54e087d470b`.
All **34 accepted distinct ordinary/counter binaries**, including all 26
binaries underlying the final table, passed the 343 span comparisons before
timing; applicable harnesses also passed all 32 expected golden projections.
`checked.json` binds results to executable hashes. Failed pruning candidates
are excluded from that number and were never timed. Held-out inputs were
not opened.

[observed] Timings are **unofficial shared Studio B**, Apple M5 Ultra/macOS
Arm64. The unchanged `bench/run.mjs` rotates nine rounds with 50 timed calls
per process, five warmups and calibrated batch one. Session two reverses the
list. Each cell is the median of nine process medians and their min–max;
ratios use the same session's arm (c). Sessions ran sequentially,
**08:15:33–08:16:12Z** and **08:16:12–08:16:51Z**: **234/234 successful rows**,
all `official:false`. No build/count session ran concurrently with these
final timing sessions. Tools are Rust 1.99.1, Apple clang 21.0.0, Node 26.11.1
and Python 3.9.6; direct rustc uses `-C opt-level=3 -C target-cpu=native`.

| Step | Instructions | Insns/byte | Session 1 ms [range] | /c | Session 2 ms [range] | /c |
|---|---:|---:|---:|---:|---:|---:|
| arm-c | 64,016,356 | 44.1169 | 2.919 [2.881–3.694] | 1.000× | 3.005 [2.866–3.060] | 1.000× |
| v2 | 216,101,350 | 148.9264 | 8.308 [8.159–10.621] | 2.846× | 8.311 [8.198–9.533] | 2.765× |
| loop-cache | 122,729,550 | 84.5792 | 6.526 [6.128–7.435] | 2.236× | 6.286 [6.194–7.152] | 2.092× |
| cleanup | 115,044,387 | 79.2829 | 5.828 [5.765–6.441] | 1.997× | 5.906 [5.778–6.588] | 1.965× |
| promote | 108,311,174 | 74.6427 | 5.425 [5.345–6.361] | 1.859× | 5.485 [5.365–5.848] | 1.825× |
| inline | 109,930,044 | 75.7584 | 5.425 [5.319–6.459] | 1.859× | 5.438 [5.316–5.989] | 1.809× |
| inline-trimmed | 109,410,911 | 75.4006 | 5.406 [5.357–6.444] | 1.852× | 5.418 [5.340–5.707] | 1.803× |
| combined | 102,129,236 | 70.3825 | 5.112 [5.067–6.170] | 1.751× | 5.178 [5.053–6.067] | 1.723× |
| combined-state | 100,641,446 | 69.3571 | 5.015 [4.959–5.870] | 1.718× | 5.045 [4.914–6.066] | 1.679× |
| call-homes | 93,720,605 | 64.5876 | 4.877 [4.679–5.524] | 1.671× | 4.781 [4.714–5.813] | 1.591× |
| final-state | 92,232,815 | 63.5623 | 4.762 [4.630–5.414] | 1.632× | 5.119 [4.649–6.032] | 1.703× |
| parity-loop-cache | 73,747,233 | 50.8230 | 3.806 [3.734–4.086] | 1.304× | 3.922 [3.740–4.184] | 1.305× |
| parity-ranges | 78,167,029 | 53.8689 | 4.012 [3.945–4.302] | 1.374× | 4.032 [3.954–4.238] | 1.342× |

[observed] Studio A's official V2RETUNE result is **2.116–2.119×** on dev,
and PARITY's is **1.293–1.297×**, in the
[V2RETUNE record](../../bench/recorded/2026-10-27-studio-a-v2retune.md).
The table above is this lane's independent Studio B run. There is no official
Studio A V2PROMO number yet. Early M1/M2/M3 sessions remain in
`m{1,2,3}-1.jsonl`; they supply milestones, not headline measurements.

[observed] Marginal gains, computed from the final paired sessions:

| Comparison | Instructions removed | Elapsed reduction, sessions 1 / 2 |
|---|---:|---:|
| Common cleanup | 7,685,163 | 10.7% / 6.0% |
| Promotion alone, including cleanup | 14,418,376 | 16.9% / 12.7% |
| Inlining alone, including cleanup | 12,799,506 | 16.9% / 13.5% |
| Promotion beyond common cleanup | 6,733,213 | 6.9% / 7.1% |
| Inlining beyond common cleanup | 5,114,343 | 6.9% / 7.9% |
| Combined beyond common cleanup | 12,915,151 | 12.3% / 12.3% |
| Recipe rerun after combined | 1,487,790 | 1.9% / 2.6% |
| Caller-home extension | 8,408,631 | 4.6% / 7.7% |
| Final full stack versus start | 30,496,735 | 27.0% / 18.6% |

[observed] Ordinary promotion and inlining remove **6.733 M / 5.114 M**
instructions beyond the common cleanup; their combination removes
**12.915 M** beyond it, including **1.068 M** of interaction. Their gains
cannot be added as independent percentages of the start. Promotion alone
leaves the **259,741 emit**, **94,546 hot ident_end** and **81,756 punct**
calls. Inlining eliminates those calls, but preserves most old home traffic.
The final remaining call graph is identical to PARITY's: `ident_end` still
has **83 vendor calls** and `trimmed_end` **27,914 root calls**. Inlined work
is charged to its caller in function tables.

[observed] Adding `trimmed_end` to inline removes another **519,133
instructions (0.47%)**, with only **0.35% / 0.38%** lower final-session
medians and overlapping ranges. M2 had the opposite elapsed ordering.
[inferred] It does not establish a repeatable gain and is omitted from
`combined` and later rows. Recipe reapplication helps the ordinary combined
row modestly. On the caller-home row it removes **1.488 M instructions**,
but changes elapsed time by **+2.4% improvement / −7.1% regression**;
shared-machine data does not establish that this final rerun pays in time.

## Residual against PARITY and the identifier-table control

[observed] GAP's unchanged basic-block probes count original instructions,
excluding probes and harness work. Counter executable hashes match
`checked.json`; all candidates execute zero external core library calls on
the concatenation. The class differences and per-function differences
reconcile exactly. Sources: `gap-*-{blocks.json,counts.txt,dynamic.json}`,
`*-attribution.json`, `results.json`.

| Class, M instructions | V2 start | Final V2 stack | PARITY loop-cache | Final − PARITY |
|---|---:|---:|---:|---:|
| Direct private-relative memory | 48.604 | 25.287 | 7.732 | +17.555 |
| Register copies | 5.828 | 6.237 | 14.464 | -8.228 |
| Explicit address arithmetic | 1.752 | 1.720 | 2.710 | -0.991 |
| Constants/pool addresses | 8.006 | 4.362 | 2.648 | +1.715 |
| Compare/Boolean/branch | 42.338 | 40.808 | 33.561 | +7.246 |
| Other memory | 6.339 | 5.041 | 5.687 | -0.647 |
| Bit/width normalization | 1.953 | 1.953 | 1.290 | +0.662 |
| Call/return | 1.014 | 0.142 | 0.142 | +0.000 |
| Other arithmetic | 6.895 | 6.684 | 5.511 | +1.173 |
| **Total** | **122.730** | **92.233** | **73.747** | **+18.486** |

[observed] Private roles use each image’s own exported frames. They are
syntactic access counts, not causal cycle shares.

| Private role, M accesses | Final V2 stack | PARITY | Difference |
|---|---:|---:|---:|
| Original assigned-register homes | 10.094 | 2.536 | +7.558 |
| Other local homes | 7.118 | 3.704 | +3.414 |
| Inout-pointer homes | 4.251 | 0.219 | +4.032 |
| Buffer descriptors | 2.810 | 0.993 | +1.817 |
| Result/link slots | 0.375 | 0.280 | +0.095 |
| Evaluation slots | 0.640 | 0.000 | +0.640 |
| Host saves | 20 accesses | 20 accesses | 0 |

| Compiled function | Final V2 instructions | PARITY instructions | Difference |
|---|---:|---:|---:|
| lex_spans | 29,573,682 | 24,479,858 | +5,093,824 |
| scan_line | 58,985,578 | 44,707,099 | +14,278,479 |
| trimmed_end | 1,976,182 | 2,514,966 | -538,784 |
| at | 202,635 | 189,126 | +13,509 |
| ident_end | 26,941 | 16,916 | +10,025 |
| vendor_end | 46,034 | 50,027 | -3,993 |
| frame | 94,108 | 94,108 | +0 |
| template_end | 1,327,655 | 1,695,133 | -367,478 |

[observed] The final V2 stack removes **30.497 M**, or **62.3%**, of
V2RETUNE's **48.982 M** instruction residual. **18.486 M remain**, including
**17.555 M additional direct private accesses**. Register copies partly
cancel those positive bins. `emit`/`punct` standalone work is zero in both
images; no residual BL/RET difference remains. Thus instruction totals alone
cannot label the remaining gap “uninlined helpers” or “tables.”

[observed] [v2promo_tables.py](v2promo_tables.py) supplies a one-factor
representation control. It starts with PARITY's exact `loop-cache`, replaces
its two word-table and two letter-table load sites with short-circuit ASCII
range membership, and deletes the **512 extra pool bytes**. It checks each
original instruction and dead flags at the continuation, preserves all
other registers, and checks the remaining 312 pool/padding bytes against V2.
It does not alter source loads, lookahead, cursor exits, calls or output
stores. Cleanup removes now-dead table-address instructions. Both binaries
pass the requested comparison suite before timing.

[observed] On that fixed PARITY shape, removing tables increases the core
count from **73,747,233 to 78,167,029**, a **4,419,796 (6.0%)** penalty. It
removes **646,935 table loads**, adds **5,263,873 compare/branch instructions**
and **440,111 constants**, and removes **637,253 copies**. Time rises from
**3.806 to 4.012 ms** and **3.922 to 4.032 ms**: **0.206 / 0.111 ms**, or
**5.4% / 2.8%**. The resulting ratio is **1.374× / 1.342× arm (c)**.

[inferred] This directly measures a table-removal penalty **on PARITY**;
it is not an exact causal percentage for V2's differently placed range
code. An accounting bridge is nevertheless informative:

```text
Final V2 − PARITY tables       = 18,485,582 instructions
PARITY ranges − PARITY tables =  4,419,796 instructions
Final V2 − PARITY ranges       = 14,065,786 instructions
```

[inferred] The table-removal control is **23.9% of the signed final
instruction residual**, conditional on this scalar range implementation.
The final image and PARITY-ranges execute exactly the same **5,040,558
other-memory instructions**, while their private-memory counts still differ
by **17.555 M**. The rest is predominantly lowering/placement/control shape,
with signed offsets between bins. The control is evidence against treating
identifier tables as the missing ~0.8–1.1 ms or as a reason to relax decision
7. It also suggests measuring an IR-level inline/cleanup port if a later
lane pursues ~1.35×; this lane's assembly route has not demonstrated it from
V2's words, so its proof price cannot be sold as that return.

[observed] Separate rotated GAP process-accounting sessions ran after the
timing sessions: **162/162 successful rows**. Process instruction counts
exceed core software counts by **0.017–0.053%**. These are process cycles
around 50 warmed calls, not exact per-PC hardware attribution.

| Core | Session 1 M cycles / software IPC | Session 2 M cycles / software IPC |
|---|---:|---:|
| arm-c | 13.334 / 4.801 | 12.646 / 5.062 |
| loop-cache | 27.396 / 4.480 | 26.651 / 4.605 |
| promote | 24.198 / 4.476 | 23.864 / 4.539 |
| inline | 23.352 / 4.707 | 23.237 / 4.731 |
| combined | 21.732 / 4.700 | 22.437 / 4.552 |
| combined-state | 21.751 / 4.627 | 21.822 / 4.612 |
| final-state | 20.265 / 4.551 | 20.061 / 4.598 |
| parity-loop-cache | 16.325 / 4.518 | 16.248 / 4.539 |
| parity-ranges | 17.128 / 4.564 | 17.198 / 4.545 |

[inferred] Final V2 executes **25.1%** more instructions than PARITY and
uses **24.1% / 23.5%** more cycles in these separate sessions. Similar
aggregate IPC supports counted work as the principal residual here.
Table removal costs only **0.804 / 0.950 M cycles** on PARITY. No latency,
cache-miss, branch-misprediction or causal cycle share is assigned to a bin.

## Prospective proof layer and price

[inferred] The following are additional **lane-hour planning ranges**, not
measured proof work or approved budgets. Existing V2 has already paid for
wide homes, defined-only initialization, its canonical pool, literal program
quoting, source-level shape refinement, recipe lowering and canonical
transport. Those assets must be reused, not charged again as SHAPE's whole
historical `all` campaign.

| Component and measured return | Layer and reusable evidence | Rough additional lane-hours and new obligations |
|---|---|---|
| Ordinary private-home promotion; 6.733 M instructions beyond cleanup | Allocation checker / live value-placement machine simulation. Reuse wide-home/undefined-cell relations, instruction semantics, frame disjointness and existing lowering composition. SEARCH's original **14–30 h** estimate is the optimistic historical calibration. | **28–60 h conservative reusable scope**, following §11.8 rather than presenting 14–30 as a reliable cap. A narrower ordinary-local attempt might fit the old estimate. Prove interference/coloring, multiple values sharing registers, dead/private memory differences, call-live saves/reloads and return/ABI preservation. The broader `call-homes` row additionally needs incoming initialization, inlined parameter/results, remaining-callee footprint exclusion and the caller's saved values; include those consumers in this conservative scope. This is not PARITY's additional global copy-web allocator. |
| Machine inlining; 5.114 M beyond cleanup, plus interaction with promotion | Interprocedural machine post-optimization refinement. Reuse frozen helper contracts, function/call semantics, frame regions and composition. V2's existing IR source substitution and unchanged-callee theorems explain the required observations but do not prove this machine rewrite. | **8–20 h**, inferred with considerable interface risk, including a first instance. Preserve argument snapshots, inout aliases, nested `at` calls, local early returns, caller continuation, saved links and suspended caller values; relate the differing call/private-cell boundaries. Pure BL/RET equality is insufficient. |
| Alternative IR/shape inlining, not the measured V2 route | Source-level program substitution, then existing generic recipe lowering. SHAPE priced inline alone at **4–10 h**, complete `all` at **11–26 h**. V2 was actually proved with literal bodies, unchanged-callee replay, one joint scan/root relation, generic recipe lowering and canonical transport (LLP 0002.003.001 §§3–4). | Historical **4–10 h + instance/integration** is a starting analogy, not a price for these assembly words or a measured ~1.35× V2 endpoint. Reuse V2's already-proved flat emit/range walk/cleanup and joint relations; new work is local renaming, cloned formal snapshots, exact returns/aliases and a newly compiled image. Do not charge table proofs or all of 11–26 again, and do not assume all that work is already closed. |
| Useful recipes and common forwarding/cleanup on V2 | Recipe compiler plus post-optimization state/CFG relations; root fusion can remain a shape row. Reuse V2's existing recipe cases and exact scalar encodings. | **20–45 h**, V2RETUNE's bundle, overlapping integration. New cloned-emit aliases must hold through all CFG predecessors, cache entry/rebuilds and calls. The extra 35 aliases/63 folds/107 flags are instances of this work, not another complete bundle. Loop-cache marginal elapsed gain remains uncertain. |
| Exact image, consumers, integration, independent review, audit and official timing | Existing acceptance boundary: unconditional `Refines lexerS3`, frozen source, ABI, canonical pool and exact accepted words. | **4–10 h reserve**, inferred, sharing work with the other rows. Testing is not a replacement for live-location/private-cell simulation at changed boundaries. |

[inferred] A conservative complete envelope is **60–135 additional
lane-hours for a proved, table-free image about 1.7× arm (c)**, conditional
on Studio A reproducing roughly the observed **1.6–1.7×** range. It combines
20–45 recipe, 28–60 promotion, 8–20 machine-inlining and 4–10 integration
hours; shared work can reduce that gross envelope. The inlining and
caller-home interfaces can also increase it. Uncertainty is at least a
factor of two, with an upward tail: S3's generic simulation took roughly
four times a revised estimate. Apply the existing reassessment/stop rules
to an actual attempt. No theorem, acceptance or speed budget is implied.

[inferred] **Correction (orchestrator, after two blind reviews):** the
original sentence said there was no supported price for ~1.3×. That was too
strong. Acceptance requires refining frozen `lexerS3` with the canonical
pool. It does not require deriving the image from V2's words. The
table-free `parity-ranges` control (1.37× on Studio A) has priced layers:

- IR inlining of `emit`/`ident_end`/`punct` on top of the proved table-free
  V2 shape, SHAPE's **4–10 h** inline row;
- `all-postopt`'s ordinary promotion, SEARCH's **14–30 h**, or **28–60 h**
  under §11.8's conservative allowance;
- the useful recipe bundle, **20–45 h**;
- integration, **4–10 h**.

These estimates overlap, are not measured and carry at least factor-two
uncertainty. As a planning band they suggest **roughly 45–125 lane-hours for
a proved table-free image near 1.35–1.4×**. That is comparable to or below
the 60–135 h price for the slower V2 assembly route above. Quoting 60–135 h
as the only priced route would steer the choice toward the slower image.

## Reproduction, verification and handoff

[observed] Generated assemblies, objects, binary images, binaries, equality
logs, executable hashes, counters, timings and command logs are under ignored
`raw/v2promo/`. `binaries.json` and `SHA256SUMS` cover the **13 final timed
binaries**. Run `raw/v2promo/rerun-interleaved.sh` from the repository root
on quiet Studio A after transferring the bundle. It checks all hashes and
runs the same two full-list sessions, reversed in session two, without
`--unofficial`. Local measurements always used that flag.

[observed] Construction uses the existing `raw/v2retune/` products. With
`E=showcase/lexer/arm-d/experiments` and `PYTHONDONTWRITEBYTECODE=1`, the
successful final-source path is below. Run the indicated build/check/count
for every new row before timing; `bench` refuses to overwrite a session.

```sh
python3 $E/v2promo.py init
python3 $E/v2promo.py cleanup loop-cache cleanup
python3 $E/v2promo.py promote loop-cache promote
python3 $E/v2promo.py inline loop-cache inline
python3 $E/v2promo.py inline-trimmed loop-cache inline-trimmed
python3 $E/v2promo.py promote inline combined
python3 $E/v2promo.py call-homes combined call-homes
python3 $E/v2promo.py retune-aliases combined combined-state
python3 $E/v2promo.py retune-aliases call-homes final-state
python3 $E/v2promo.py tables
# build NAME; verify NAME NAME-count; count NAME for each new final row.
# Also verify/recount the four copied ordinary/counter controls.
python3 $E/v2promo.py bench arm-c v2 loop-cache cleanup promote inline inline-trimmed combined combined-state call-homes final-state parity-loop-cache parity-ranges --session 1
python3 $E/v2promo.py bench arm-c v2 loop-cache cleanup promote inline inline-trimmed combined combined-state call-homes final-state parity-loop-cache parity-ranges --session 2
python3 $E/v2promo.py cycles arm-c loop-cache promote inline combined combined-state final-state parity-loop-cache parity-ranges --session 1
python3 $E/v2promo.py cycles arm-c loop-cache promote inline combined combined-state final-state parity-loop-cache parity-ranges --session 2
python3 $E/v2promo.py summary
python3 $E/v2promo.py manifest
shasum -a 256 -c $E/raw/v2promo/SHA256SUMS
sh -n $E/raw/v2promo/rerun-interleaved.sh
npm run check
```

[observed] The first table-removal assembly failed because dead byte-label
aliases still referred to the deleted tables. The script now removes those
aliases after checking that the corresponding ADRs are dead; it rebuilt and
passed the entire comparison suite. An initial shell lacking `set -e` then
attempted verification of missing binaries; it recorded execution failures,
not equality, and supplied no timing result. Subsequent construction used
`set -e` and checked executable bindings.

[observed] An additional private dead-store experiment built but failed the
dev comparison on **one refusal span in one file** (`params.contract`,
expected bad column 37, obtained 1). All four ordinary/counter pruning
candidates were rejected before timing; no correctness result or speed is
claimed for them. The failed source snapshots, generated products and log
remain in `raw/v2promo/failed-prune-*.py` and the pruning equality log.
The pruning transformation is removed from the maintained driver. A future
attempt needs stronger alias/call-memory facts; this lane does not claim
a diagnosed root cause. Earlier limited alias-matcher experiments also
remain in raw; the final source and final table use the CFG-aware matcher.

[inferred] Choices beyond the brief: assembly-level cloning with the old
call protocol; a common-cleanup control; inline-before-promote ordering;
reporting caller-save/formal/result-home reuse as a separate extension;
CFG propagation for the existing state-alias recipe; the table-removal
counterfactual on PARITY; separate process-cycle sessions; omitting
`trimmed_end` from the combined path for lack of a repeatable elapsed gain;
and the proof ranges above. No global copy allocator or load scheduler was
added to a V2 candidate.

[observed] Files created are this report and `v2promo.py`,
`v2promo_alloc.py`, `v2promo_tables.py`, `v2promo_summary.py`. No existing
tracked file is changed. No proof, Lean process, validator edit, frozen-IR
edit, deployed-image edit, default build change, subagent, remote command,
staging operation or commit was used. All requested prototype, comparison,
unofficial timing, attribution and handoff work is complete. Open work is
the orchestrator's Studio A run, the proof campaign if authorized, whether
IR-level inline/cleanup can recover the faster range control on V2, and the
rejected dead-store rule. This report starts none of those campaigns.

## Verification results and wall-clock milestones

| Command / family actually run | Result |
|---|---|
| `v2promo.py init`; `build NAME` for each constructed row | Thirteen retained new variants build as ordinary/counter pairs; common `gap_usage.c` passes `-Wall -Wextra -Werror`. Two additional pruning pairs built but were rejected by comparison. |
| `v2promo.py verify ...`, grouped controls and each new pair | **34 distinct accepted binaries × 343 inputs**, zero span differences or execution failures; applicable expected projections **32/32**. The rejected pruning run has the one dev-file difference described above. |
| `v2promo.py count ...` for all four controls and candidates | Final table's **13 counts** reconcile to the original-block/function sums, checked counter hashes and zero executed external core calls. V2/V2RETUNE/PARITY/clang controls reproduce their retained counts exactly. |
| `v2promo.py bench ... --session 1/2` | Final pair **234/234** successful rows; nine rotations, executable bindings, batch and output counts pass. Milestone sessions are retained separately. |
| `v2promo.py cycles ... --session 1/2` | **162/162** process-accounting rows pass output and executable bindings. |
| `v2promo.py summary` | All final timings, counter bindings, private roles and signed class/function differences reconcile exactly. |
| `PYTHONDONTWRITEBYTECODE=1 python3 .../raw/v2promo/reproduce-check.py` | Final source regenerates **9/9 constructed final-table cores byte-for-byte**. This includes machine cloning, both allocators, extended alias/recipe reruns and table removal. |
| Complete linked extent / pool / stack check | **11/11** final canonical-pool private cores equal their assembled image bytes, retain exactly V2's 312 pool/padding bytes and contain zero SP operations. Arm (c) and the unchanged table-bearing PARITY control are excluded from this no-SP/pool assertion. Source: `pool-stack-linked-check.json`. |
| `v2promo.py manifest`; `shasum -a 256 -c .../SHA256SUMS`; `sh -n .../rerun-interleaved.sh` | **13/13** executable hashes match; handoff script passes shell syntax. |
| `PYTHONDONTWRITEBYTECODE=1 python3 .../raw/v2promo/source-checks.py` | Four Python sources parse; all five new files pass explicit 1,500-line, whitespace, final-newline, local-link and LLP-anchor checks; all 34 accepted executable hashes still match. |
| `git diff --check`; protected-path `git diff --exit-code -- ...`; `git check-ignore .../raw/v2promo/bins/final-state` | Pass; frozen IR, validator packages, deployed images and default arm (d) source/build paths unchanged; bundle is ignored. |
| `npm run check` | Pass: **22/22** caps regressions, seven budget categories, issue format, **129 LLP documents / 4,532 references / 6,774 tracked files**, zero errors or unchecked refs; **5.55 s** in the recorded first final gate run. |

[observed] New files remain untracked, as required by the lane's no-staging
rule. The gate sees tracked files only; the orchestrator must rerun it after
adding these five files. Explicit source checks cover them now. Exact
assembler/rustc/check commands and their logs remain in `commands.txt` and
per-operation logs. No committed or staged changes exist from this lane.

[observed] UTC milestones were recorded with `date -u` and retained in
`raw/v2promo/milestones.txt`:

| Event | UTC, 2026-10-27 |
|---|---|
| Start | 08:02:26 |
| M1: promote checked and timed | 08:05:31 |
| M2: inline checked and timed | 08:07:02 |
| M3: combined checked and timed | 08:11:27 |
| Final full-list timing and cycle sessions complete | 08:17:38 |
| M4: attribution, report, final npm check complete | 08:26:49 |
| End | 08:27:55 |

[observed] The final gate rerun passed in **7.70 s**, with the same counts
and zero errors. End: **2026-10-27T08:27:55Z**; elapsed **25.48 minutes**.
All work completed before the **13:02:26 UTC** five-hour hard stop.
