# V2 retune: the useful recipes help, but the result is about 2.1× arm (c)

**Status:** Unproved prototype and prospective proof pricing; no receipts
**Author:** Codex, lane sc-v2retune
**Date:** 2026-10-27 UTC

[observed] The cumulative, table-free V2 stack takes **6.452 / 6.226 ms**,
or **2.132× / 2.096× arm (c)**, in two sequential interleaved sessions on
shared Studio B. The unchanged PARITY `loop-cache` control takes
**3.811 / 3.791 ms** in those same sessions: the V2 stack is **69.3% / 64.2%
slower**. Its **122,729,550** core instructions exceed PARITY's **73,747,233**
by **48,982,317**, or **66.4%**. Sources: `raw/v2retune/table-{1,2}.jsonl`,
`results.json`, `gap-*-dynamic.json`.

[observed] PARITY's official Studio A `loop-cache` result is
**1.295–1.299× arm (c)** ([record](../../bench/recorded/2026-10-27-studio-a-parity.md)).
The comparison above reruns that exact binary on Studio B; there is no
official Studio A V2-retune result yet.

[inferred] **The evidence prices an image at about 2.1× arm (c), not parity
and not the earlier ~1.3×.** Routing, newline fusion, addresses, state caches,
flags and immediates carry useful gains onto V2. Loop caching reduces the
instruction count but has a mixed elapsed result. The canonical stack does
not recover PARITY's endpoint. Most of its additional instructions are
private-memory operations left by the fixed homes and call protocol; the
earlier stack began after unproved private-home promotion and cleanup, and
also had inlined helpers and identifier tables. Those prerequisites cannot
be silently credited to V2's existing proof.

## Boundary and construction

[observed] Governing context: [LLP 0000](../../../../llp/0000-fire.explainer.md),
[LLP 0002.003 §11.8](../../../../llp/0002.003-validated-native-backend.rfc.md#118-s4-the-route)
(decision 7: canonical pools), [LLP 0002.003.001 §7](../../../../llp/0002.003.001-s4-search-record.research.md#7-the-unproved-parity-screen)
(decision 15), [PARITY.md](PARITY.md), [GAP.md](GAP.md),
[SEARCH.md](../../../SEARCH.md), and the [V2 selection instructions](../README.md#select-the-proved-v2-and-v2-lite-recipe-images).
Foundation is empty; only the implemented subset binds. The brief and this
lane's choices are [inferred] (orchestrator/lane), not statements confirmed
by ccheever. No policy or LLP change is proposed by this measurement.

[observed] The starting words are the deployed
`image/s4v2/lexer-image.json`, pinned by
`S4V2R.V2.lexer_shape_recipe_refines`: **8,324 words**, **8,246 code words**,
SHA-256 of all little-endian words
`f2821ad4d1a0ba8bc2c304db3b90a34c610c00fdf5e5c9f6ee9ae92b56d7c7cf`.
The canonical pool is the original **309-byte threshold pool plus three
padding bytes**. Frame allocation remains 25,904 bytes.

[observed] The S4 route is reconstructed from
`validator-s4shape/S4Shape/V2/{Program,CheckedCompilation}.lean`,
`validator-s4v2r/S4V2R/V2/Stage/{Program,Lowered}.lean`, and
`validator-s4v2r/V2R-NOTES.md`. It is V2's literal table-free shape and
checked allocation, compiled by the `atomicWide` recipe compiler. Lane
`sc-s4meas` retained the exact prototype and its frame export in
`../sc-s4meas/showcase/lexer/arm-d/experiments/raw/lite/` relative to this
worktree root. Its `v2-recipe.json` supplies function labels, named homes,
descriptor bounds and temporaries. Its ordinary `bins/v2-recipe` is copied
as `v2-reference`. The metadata is retained as `v2-frames.json` with a source
path and SHA in `inputs.json`; it supplies no candidate instruction words.

[observed] [v2retune.py](v2retune.py) emits the pinned words with those
labels, decodes them with the existing tooling, and reassembles them. Both
the initial assembly and the disassemble/reassemble round trip match the
complete pin byte-for-byte. Saved-link stores independently match all 18
function labels and frame link offsets. The ordinary rebuilt baseline and
reference binary's complete linked core extents also match the pin.
The initial paired timing was **8.203 / 8.192 ms**, a **0.13%** difference;
arm (c) was **2.919 ms**, giving rebuilt V2 **2.810× arm (c)**. This matches
the proved V2's approximately 2.8× ratio; the absolute time is higher than
Studio A's 7.598 ms. Sources: `m1-1.jsonl`, `*-linked.json`, `v2.bin`,
`v2-pinned-words.s`; historical time: LLP 0002.003.001 §4.

[observed] The cumulative construction follows PARITY's row order:

1. **routing:** existing operand and result-destination routing and dead
   cleanup, starting directly from V2. No home promotion is inserted.
2. **newline:** replace V2's exact 32-word root loop with the eight-word
   scalar fused recipe, then apply the same routing. Like PARITY, it matches
   original coordinates before routing can erase them. The matcher checks
   the complete slice, dead physical scratch/flags at exit, and absence of
   outside consumers of the two eliminated scratch homes.
3. **addresses:** share the four token-store addresses in V2's standalone
   `emit`, retaining its calls and output-store order. Extend indexed
   addressing to follow V2's private scratch staging and power-of-two
   scales: **35** additional memory operands fold. Unknown stores and calls
   clear memory facts. This matcher changes final address operands without
   adding a general scratch-store elimination pass.
4. **state:** resolve **16** scanner inout accesses to the actual root
   state homes; retain write-through stores and reload live caches after
   calls. Apply the existing descriptor/pointer cache coloring to all V2
   functions, including its retained standalone helpers, rather than only
   root and scanner. Void functions use their first temporary as the end
   of the descriptor region. Cache assignments are in `state-allocation.json`.
5. **flags:** existing CFG condition tracking, flag branches and cleanup;
   **141** initial branch substitutions.
6. **immediates:** existing immediate/width cleanup and branch layout;
   **255** initial operand/width rewrites.
7. **loop-cache:** existing invariant descriptor/pool hoisting, with V2
   frame metadata. **Nine** loops get descriptor caches: four have no
   static call; four have one; one has three. There are seven static
   post-call reload sites. No table address exists to cache. The root's
   fused newline source base is included. Source: `loop-cache-hoists.json`.

[observed] [v2retune_recipes.py](v2retune_recipes.py) holds the layout ports.
`parity_cache.py` gains optional frames/function selection and void-function
descriptor bounds; `parity_schedule.py` gains optional frames and the same
bounds. Existing PARITY defaults remain. The global allocator and load
scheduler are never invoked. No Lean process, proof, receipt, default-build
change, frozen-IR change, validator-package change, new pool, subagent,
remote command, staging operation or commit is used.

[observed] Every ordinary candidate retains exactly the original 312 pool
and padding bytes. The complete linked extents of all eight cumulative
images and `v2-reference` equal their assembled core bytes. The final core
is **6,665 code words / 6,743 total words**, SHA-256
`db2f7b39e8e631751d6c7865cddb959776ce5fe014ef2fa9ccf54543e792031d`.
These are experimental image/hash records, not proof receipts.

## Cumulative measurements

[observed] All timings here are **unofficial shared Studio B**, Apple M5
Ultra/macOS Arm64. The unchanged `bench/run.mjs` rotates nine rounds, with
50 timed calls per process, five warmups and calibrated batch one; session
two reverses the list. Each cell is the median of nine process medians,
with their min–max. Ratios use their own session's arm (c) or rebuilt V2.
The final sessions are sequential: **07:34:25–07:35:07Z** and
**07:35:07–07:35:46Z**, **198/198 successful rows**, all `official:false`.
Tools are the existing Rust 1.99.1, Apple clang 21.0.0, Node 26.11.1 and
Python 3.9.6; direct rustc uses `-C opt-level=3 -C target-cpu=native`.

[observed] Only the **310 dev files**, **32 goldens**, and
`bench/raw/dev-accepted.cat` were executed. The concatenation is
**1,451,061 bytes, 259,741 tokens, zero refusals**, SHA-256
`eb0a89da0b4ae5c1847d8e9d2260e8cacfdbb8f00dab2a3fd031b54e087d470b`.
All **21 distinct ordinary/counter binaries** passed dev, concatenation and
golden span equality before timing; applicable binaries also passed all 32
expected golden projections. Held-out inputs were not opened. `checked.json`
binds those results to executable SHAs.

| Step | Core instructions | Instructions/byte | Session 1 ms [range] | /c | /V2 | Session 2 ms [range] | /c | /V2 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| arm-c | 64,016,356 | 44.1169 | 3.027 [2.900–3.680] | 1.000× | 0.323× | 2.971 [2.913–3.036] | 1.000× | 0.358× |
| V2 reference, same pinned core | 216,101,350 | 148.9264 | 9.014 [8.303–12.759] | 2.978× | 0.961× | 8.293 [8.154–9.171] | 2.792× | 0.999× |
| V2 rebuilt | 216,101,350 | 148.9264 | 9.380 [8.260–13.115] | 3.099× | 1.000× | 8.304 [8.221–11.749] | 2.795× | 1.000× |
| routing | 184,459,115 | 127.1202 | 8.695 [7.788–9.154] | 2.873× | 0.927× | 7.796 [7.756–8.056] | 2.625× | 0.939× |
| newline | 158,395,845 | 109.1586 | 7.608 [7.141–11.059] | 2.514× | 0.811× | 7.194 [7.105–8.858] | 2.422× | 0.866× |
| addresses | 144,603,362 | 99.6535 | 6.958 [6.771–8.479] | 2.299× | 0.742× | 6.854 [6.748–7.342] | 2.307× | 0.825× |
| state | 142,867,367 | 98.4572 | 6.641 [6.555–7.605] | 2.194× | 0.708× | 6.606 [6.503–7.421] | 2.224× | 0.796× |
| flags | 136,561,596 | 94.1115 | 6.456 [6.412–7.479] | 2.133× | 0.688× | 6.513 [6.420–7.481] | 2.192× | 0.784× |
| immediates | 124,446,931 | 85.7627 | 6.346 [6.225–7.242] | 2.097× | 0.677× | 6.259 [6.243–7.504] | 2.107× | 0.754× |
| loop-cache | 122,729,550 | 84.5792 | 6.452 [6.218–6.978] | 2.132× | 0.688× | 6.226 [6.156–6.486] | 2.096× | 0.750× |
| PARITY loop-cache control | 73,747,233 | 50.8230 | 3.811 [3.762–4.037] | 1.259× | 0.406× | 3.791 [3.760–3.972] | 1.276× | 0.456× |

[observed] Session one's broad baseline ranges show shared-machine noise:
the two byte-identical V2 cores differ by 4.1% in their medians there,
versus 0.13% in M1 and 0.14% in session two. No timing row is discarded from
the final pair. The earlier direct port, M1/M2 measurements and a briefly
overlapping preliminary pair remain in `first-port/`, `m*-1.jsonl`, and
`overlap-table-{1,2}.jsonl`; the overlap pair supplies no headline number.
The first port was extended after its zero indexed-fold count exposed V2's
scratch staging; its final count was 129,508,212. The final layout ports and
helper caches lower that to 122,729,550.

[observed] Marginal gains are cumulative, not standalone ablations. The
table below compares each V2 row with its immediate predecessor; PARITY's
comparison is its original two Studio B sessions, not Studio A.

| Row | V2 instructions removed | V2 elapsed reduction, sessions 1 / 2 | PARITY elapsed reduction, sessions 1 / 2 | Did the gain carry? |
|---|---:|---:|---:|---|
| routing | 31,642,235 | 7.3% / 6.1% | 11.3% / 9.2% | Yes, smaller: V2 still reloads many private homes. |
| newline | 26,063,270 | 12.5% / 7.7% | 7.8% / 11.4% | Yes; V2 additionally removes two loop scratch homes. |
| addresses | 13,792,483 | 8.5% / 4.7% | 2.4% / 4.8% | Yes, after the scratch-staged matcher port. |
| state | 1,735,995 | 4.6% / 3.6% | 3.5% / 1.1% | Yes; helper descriptors help, but retained calls constrain caches. |
| flags | 6,305,771 | 2.8% / 1.4% | 4.9% / −0.8% | Yes, modest; memory-staged Booleans still block some substitutions. |
| immediates | 12,114,665 | 1.7% / 3.9% | −0.4% / 7.0% | Yes here; V2 had much more remaining recipe scaffolding. |
| loop-cache | 1,717,381 | −1.7% / 0.5% | 1.2% / 0.5% | Instruction saving carries; elapsed gain is unresolved. |

[inferred] On the less disrupted second session, the full stack removes
**25.0% of V2's elapsed time** (1.334× faster) and **43.2% of instructions**.
PARITY's original full useful stack removed about **27–29%** of its
all-postopt baseline time. Thus much of the fractional recipe gain survives,
but the starting shape/lowering advantage does not. The final same-session
ratio excess over PARITY is **0.872 / 0.820 points of arm (c)**, before any
Studio A run. This is not evidence for canonical ~1.3×.

## Attribution against PARITY's loop-cache

[observed] GAP's unchanged basic-block counters, category bins and local
address-producer slice are reused. Probe instructions and harness work are
excluded. Counter SHAs are checked against `checked.json`; class and function
differences reconcile exactly to **48,982,317**. No candidate makes external
core library calls on the concatenation. Sources: `gap-*-{blocks.json,counts.txt,dynamic.json}`,
`*-attribution.json`, and `results.json`.

| Class, M instructions | V2 full stack | PARITY loop-cache | arm (c) | V2 − PARITY |
|---|---:|---:|---:|---:|
| Direct private-relative memory | 48.604 | 7.732 | 2.406 | +40.872 |
| Register copies | 5.828 | 14.464 | 2.750 | −8.637 |
| Explicit address arithmetic | 1.752 | 2.710 | 0.470 | −0.958 |
| Constants/pool addresses | 8.006 | 2.648 | 2.030 | +5.358 |
| Compare/Boolean/branch | 42.338 | 33.561 | 39.294 | +8.777 |
| Other memory | 6.339 | 5.687 | 6.120 | +0.652 |
| Bit/width normalization | 1.953 | 1.290 | 1.368 | +0.662 |
| Call/return | 1.014 | 0.142 | 0.486 | +0.872 |
| Other arithmetic | 6.895 | 5.511 | 9.092 | +1.383 |
| **Total** | **122.730** | **73.747** | **64.016** | **+48.982** |

[observed] The **40.872 M private accesses are 83.4% of the signed
instruction difference**, not 83.4% of elapsed time. Their roles follow
each shape's own frame export:

| Private role, M accesses | V2 full stack | PARITY loop-cache | Difference |
|---|---:|---:|---:|
| Original assigned-register homes | 19.457 | 2.536 | +16.921 |
| Other local homes | 18.675 | 3.704 | +14.971 |
| Inout-pointer homes | 5.030 | 0.219 | +4.811 |
| Buffer descriptors | 3.262 | 0.993 | +2.269 |
| Result/link slots | 1.505 | 0.280 | +1.225 |
| Evaluation slots | 0.675 | 0 | +0.675 |
| Host saves | 20 accesses | 20 accesses | 0 |

[observed] Per-function differences count compiled symbols. An inlined
helper's work moves into its caller, so a missing symbol is not a claim
that its source work disappeared.

| Function | V2 full stack instructions | PARITY loop-cache | Difference |
|---|---:|---:|---:|
| lex_spans | 31,028,685 | 24,479,858 | +6,548,827 |
| scan_line | 48,067,524 | 44,707,099 | +3,360,425 |
| emit | 8,571,453 | 0, inlined | +8,571,453 |
| ident_end | 16,168,910 | 16,916 | +16,151,994 |
| punct | 7,837,556 | 0, inlined | +7,837,556 |
| trimmed_end | 6,788,194 | 2,514,966 | +4,273,228 |
| at | 189,126 | 189,126 | 0 |
| vendor_end | 145,746 | 50,027 | +95,719 |
| frame | 131,079 | 94,108 | +36,971 |
| template_end | 3,801,277 | 1,695,133 | +2,106,144 |
| Other functions | 0 | 0 | 0 |
| **Total** | **122,729,550** | **73,747,233** | **+48,982,317** |

[observed] The weighted call graph makes the remaining protocol explicit:
V2 calls `emit` **259,741** times (218,898 from scanner, 40,843 from root),
`ident_end` **94,546** times from scanner, and `punct` **81,756** times.
PARITY has no such scanner calls. `trimmed_end` still has 27,914 root calls
in both images, and its V2 body has **4.032 M other-local-home accesses**
versus zero in PARITY. Both use the same unchanged helper shape there;
the measured difference is in lowering/promotion, not identifier tables.
Sources: `results.json` → `calls`, `privateRoles`; construction:
[shape.py](shape.py) and [promote.py](promote.py).

[inferred] The dependency is therefore broader than the two identifier
tables. PARITY's prior private-home promotion and cleanup remove traffic in
unchanged helpers, while inlining removes argument/result/home-save traffic
and exposes predicates to cleanup. The table-driven identifier walk also
differs from V2's range walk. The `ident_end`/scanner symbol split cannot
assign a causal share to tables versus inlining versus promotion. No
one-factor shape ablations were performed here; **48.982 M is their combined
residual after the specified recipe stack**, not a table-only penalty. The
41 M extra private operations are not copies that a later copy-only allocator
would automatically erase.

[observed] Two separate rotated GAP process-accounting sessions have
**72/72 successful rows**. Process instruction counts exceed core software
counts by **0.08–0.33%**, consistent with a small process/driver boundary
overhead; they are not exact hardware counts for an isolated core.

| Core | Session 1 M cycles / software IPC | Session 2 M cycles / software IPC |
|---|---:|---:|
| arm-c | 13.498 / 4.743 | 13.492 / 4.745 |
| V2 | 39.081 / 5.530 | 38.008 / 5.686 |
| V2 loop-cache | 28.832 / 4.257 | 28.442 / 4.315 |
| PARITY loop-cache | 17.377 / 4.244 | 17.266 / 4.271 |

[inferred] V2 and PARITY's useful stacks have similar aggregate software
IPC here. Their **1.66× / 1.65× cycle ratio** tracks the **1.66× instruction
ratio**. This supports the counted extra work as the principal explanation
for their elapsed difference; it does not measure latency, misses or branch
misprediction per function or prove a causal cycle allocation.

## Prospective proof layers and price on V2

[inferred] Prices below are **lane-hours**, with at least factor-two
uncertainty, refining [PARITY's table](PARITY.md#which-proof-layer-would-carry-the-useful-changes).
No proof work was done. Existing V2 shape, allocation and recipe composition
are starting assets; neither SHAPE's historical 11–26 h `all` refinement
nor its old private-home promotion is included as a prerequisite. The changed
machine boundaries still need a value-placement relation that permits dead
scratch cells; testing alone supplies no such relation.

| Useful row | S4 proof layer | Rough lane-hours and V2-specific obligation |
|---|---|---|
| Routing, 6–7% measured marginal reduction | Recipe compiler for direct destinations; post-optimization for operand/result reuse | **1–3 local + 2–6 integration**. Start from V2's existing recipe rows, preserve fixed-home/call facts, and permit dead scratch destinations. No shared-home allocator is assumed. |
| Newline, 8–13% | Shape refinement plus recipe compiler | **2–5 shape + 1–3 recipes**. V2 already has the source relation; extend the root loop relation for the fused predicate and two dead scratch homes, exact cursor exits, checked source access and progress. |
| Addresses, 5–9% | Recipe compiler; shape/alias facts for four stores | **1–3 local + 1–4 consumers**. Use existing indexed encodings; prove V2's scratch-staged address normalization and shared standalone emit address, preserving output initialization and ntok commit order. No new table or inlining proof. |
| State/descriptor/pointer caches, 4% | Shape refinement for root/scanner aliases; post-optimization for live write-through caches | **6–16 shared state/call relation + 1–3 helper integration**, overlapping. Cover 16 resolved accesses, wide homes, immutable helper descriptors, incoming loads, void-function bounds and all post-call reloads. The measured weak point remains fixed call/home traffic. |
| Flag branches, 1–3% | Recipe compiler locally; post-optimization for CFG NZCV facts | **1–3 local + 2–5 merge/continuation integration**. Existing V2 condition rows help; register facts do not automatically transport through staged Boolean homes. |
| Immediates and widths, 2–4% | Recipe compiler | **0.75–1.5 immediates + 0.5–2 widths**. More worthwhile on this V2 target than on PARITY's already-cleaned baseline; retain exact zero-extension and W-store semantics. |
| Loop caches, elapsed result mixed | Post-optimization, or explicit shape snapshots | **3–8 optional**, overlapping state work. Nine loops and seven static reload sites need entry initialization, descriptor invariance, exit liveness and call rebuilding. No table facts. Price only after Studio A confirms an elapsed benefit. |
| Exact image, coverage, audit, independent review and timing | Existing S4 composition/acceptance layers | **2–4 integration/review**, overlapping. Preserve canonical `Refines lexerS3`, ABI, source pin, original pool and unconditional headline. |

[inferred] A shared implementation/proof attempt for the helpful rows is
roughly **20–45 lane-hours**, including integration, with overlapping
obligations; this is a planning range, not the sum of the cells or an
approved budget. Loop caching is conditional within that range. The
**28–60 h reusable allocator campaign is excluded**. Certifying this measured
bundle would buy an image **about 2.1× arm (c)**. Reaching ~1.3× on canonical
V2 would require additional demonstrated lowering/shape work and a new
price, especially for private-home and interprocedural traffic. The present
results do not justify quoting PARITY's 1.3× as the return on this proof
budget. Studio A should decide the official number before ccheever receives
that budget together with S6's.

## Reproduction, verification and handoff

[observed] All generated assembly, objects, binaries, image bytes, frame
metadata, equality records, counters, timings and logs are in ignored
`raw/v2retune/`. `binaries.json` and `SHA256SUMS` list all **11 timed
binaries** and executable hashes. Run `raw/v2retune/rerun-interleaved.sh`
from the repository root on quiet Studio A after transferring the bundle.
It checks all hashes and runs two full-list sessions, reversed in session
two, with the existing harness and no `--unofficial` flag. The lane's own
measurements always used `--unofficial`.

[observed] Construction and verification commands, with
`E=showcase/lexer/arm-d/experiments` and `PYTHONDONTWRITEBYTECODE=1`:

```sh
python3 $E/v2retune.py init
python3 $E/v2retune.py build v2
python3 $E/v2retune.py verify arm-c arm-c-count v2 v2-count v2-reference parity-loop-cache parity-loop-cache-count
python3 $E/v2retune.py count arm-c v2 parity-loop-cache
python3 $E/v2retune.py bench arm-c v2 v2-reference --label m1
python3 $E/v2retune.py rewrite routing newline addresses
python3 $E/v2retune.py build routing newline addresses
python3 $E/v2retune.py verify routing routing-count newline newline-count addresses addresses-count
python3 $E/v2retune.py count routing newline addresses
python3 $E/v2retune.py bench arm-c v2 routing newline addresses --label m2
python3 $E/v2retune.py rewrite addresses state flags immediates loop-cache
python3 $E/v2retune.py build addresses state flags immediates loop-cache
python3 $E/v2retune.py verify addresses addresses-count state state-count flags flags-count immediates immediates-count loop-cache loop-cache-count
python3 $E/v2retune.py count addresses state flags immediates loop-cache
python3 $E/v2retune.py bench arm-c v2-reference v2 routing newline addresses state flags immediates loop-cache parity-loop-cache --session 1
python3 $E/v2retune.py bench arm-c v2-reference v2 routing newline addresses state flags immediates loop-cache parity-loop-cache --session 2
python3 $E/v2retune.py cycles arm-c v2 loop-cache parity-loop-cache --session 1
python3 $E/v2retune.py cycles arm-c v2 loop-cache parity-loop-cache --session 2
python3 $E/v2retune.py linked v2-reference v2 routing newline addresses state flags immediates loop-cache
python3 $E/v2retune.py summary
python3 $E/v2retune.py manifest
shasum -a 256 -c $E/raw/v2retune/SHA256SUMS
sh -n $E/raw/v2retune/rerun-interleaved.sh
npm run check
```

[observed] `build`/`rewrite` succeeded for all final images; `verify` passed
all 343 inputs for every selected ordinary/counter binary, with zero span
differences or execution failures; applicable expected-output checks passed
32 goldens. `count` and `summary` reconcile every instruction, function and
class with checked counter SHAs. Final `bench` has 198/198 successful rows;
`cycles` has 72/72; `linked` has nine complete-image equalities; `SHA256SUMS`
has 11/11 matches; `sh -n` passes. The four edited Python sources also pass
`ast.parse` and an explicit 1,500-line check without writing bytecode. Exact
subprocess invocations and earlier iterations remain in `commands.txt`.

[inferred] Choices beyond the brief: use the retained exact-image S4
prototype as the reference instead of regenerating receipts; borrow its
metadata read-only; extend addresses through scratch cells and extend
descriptor caches to retained helpers; retain the old PARITY final control
in every final session; add linked-byte comparisons and separate cycle
accounting. No new algorithm, helper inlining, private-home promotion,
global allocation or scheduling was added. The preliminary overlap pair
was retained and replaced by sequential sessions for the report.

[observed] All requested prototype, correctness, timing, attribution and
handoff work is complete. No proof or official Studio A measurement is
claimed. Open questions are the official ratio, loop caching's marginal
elapsed benefit, and separate causal prices/gains for canonical private-home
promotion versus helper inlining versus identifier representation. No
additional proof/performance campaign is started by this report.

## Wall-clock milestones

[observed] UTC timestamps were recorded with `date -u` at the start and
milestones; `raw/v2retune/milestones.txt` retains construction/timing stamps.

| Event | UTC, 2026-10-27 |
|---|---|
| Start | 07:23:59 |
| M1: exact V2 rebuilt, span-equal, reference time matches | 07:28:19 |
| M2: routing + newline + addresses checked and timed | 07:29:32 |
| M3: final full stack, checked and sequential timing pair complete | 07:35:47 |

| M4: attribution, report, npm check complete | 07:43:21 |
| End | 07:44:02 |

[observed] `npm run check` passed in **9.66 s**: seven budget categories,
**22/22** caps regression tests, issue formatting, and **4,527 references
in 6,767 files / 129 LLP documents**, zero errors or unchecked references.
The source cap uses tracked paths; the two new Python files also passed
explicit syntax/cap checks (**362 / 166 lines**). The orchestrator must
rerun the gate after adding these files; this lane did not stage them.
`git diff --check` passed. A scoped `git diff --exit-code --` over the
frozen IR, all four validator packages, deployed images and default arm (d)
sources/build files exited zero. `git check-ignore` confirms the binary
bundle is ignored. All work completed in about **20 minutes**, inside
the five-hour limit. No required prototype work is left incomplete.
