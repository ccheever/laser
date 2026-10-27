# Block layout on the priced route and V2: a substantial route gain, a small V2 gain

**Status:** Unproved measurements; unofficial Studio B; no proofs or receipts
**Author:** Codex, lane sc-layout2
**Date:** 2026-10-27 UTC

[observed] **Layout helps the priced route, but does not buy ~20% everywhere.**
Across four interleaved sessions, table-free `parity-ranges` takes
**1.129–1.143× arm (c)** after layout, **0.826–0.840× its base**:
**16.0–17.4% less elapsed time**. The table-bearing `loop-global` reaches
**1.037–1.065× c**, **0.808–0.826× base**, a **17.4–19.2% reduction**.
An unproved copy of the exact proved V2 words reaches **2.690–2.760× c**,
**0.961–0.969× the same-wrapper base**, only **3.1–3.9% less time**.
These are ranges of session medians, not confidence intervals. Sources:
[`raw/layout2/results.json`](raw/layout2/results.json),
`final-{1,2}.jsonl`, and `chain-{1,2}.jsonl`.

[inferred] The large benefit is therefore **not confined to REGSTATE's
unpriced images**, but it is substantially smaller on V2's words. This
supports considering the incremental proved-layout layer for route (b).
It is a weaker standalone proposition for current V2. Quiet Studio A
No proved image was changed or produced.

[observed] **Studio A confirms it** (orchestrator, after this lane;
[record](../../bench/recorded/2026-10-27-studio-a-layout2.md)). Ratios to
arm (c):

| Image | Base, dev / held-out | With layout, dev / held-out |
|---|---:|---:|
| `parity-ranges` | 1.360 / 1.362 | **1.138–1.139 / 1.140** |
| `loop-global` | 1.279–1.283 / 1.282 | **1.039–1.042 / 1.047** |
| `v2-copy` | 2.794–2.797 / 2.829 | 2.684–2.686 / 2.694 |

`v2-copy` times within 0.2% of the deployed `d-s4v2`.

## Boundary and governing context

[observed] Read [PMU.md](PMU.md), including its proof layer and rerun bundle;
[REGSTATE.md](REGSTATE.md), [PARITY.md](PARITY.md), [V2PROMO.md](V2PROMO.md),
[V2CLANG.md](V2CLANG.md), and
[LLP 0002.003.001 §§7.2–7.3](../../../../llp/0002.003.001-s4-search-record.research.md#72-promotion-and-inlining-on-v2-and-the-table-free-control).
Decision 18 is in §7.2 of this checkout; §8 records S6. The `llp-orient`
scope is Compiler/measurement. Foundation is empty; the governing program
is in current. Constraints are
[LLP 0002.003 §3.3](../../../../llp/0002.003-validated-native-backend.rfc.md#33-the-proved-boundary-and-the-timed-boundary),
[§3.6](../../../../llp/0002.003-validated-native-backend.rfc.md#36-benchmark-discipline),
and [§11.8](../../../../llp/0002.003-validated-native-backend.rfc.md#118-s4-the-route).
No design-document change or skill handoff is needed.

[inferred] The assignment and choices below are orchestrator/lane instructions,
not statements confirmed by ccheever. The experiment authorizes measurement
only. No Lean process, proof, validator-package edit, frozen-IR edit, deployed
image edit, default-build change, held-out tuning, subagent, remote command,
staging operation or commit was used.

[observed] The only executed inputs are **310 dev files, their concatenation,
and 32 authorized goldens**. The concatenation has **1,451,061 bytes,
259,741 tokens, zero refusals**, SHA-256
`eb0a89da0b4ae5c1847d8e9d2260e8cacfdbb8f00dab2a3fd031b54e087d470b`.
The reused profile is the corresponding existing dev concatenation's block
visits, exactly the profile source PMU used. Original inputs and the original
script are pinned in `raw/layout2/original-pins.json`.

## Construction and checks before timing

[observed] Extended the existing
[`raw/pmu/experiments.py`](raw/pmu/experiments.py), retaining its greedy
frequency-ordered chain joins, entry chain first, then hot chains. The
extension adds targets, a separate output directory, reusable per-function
layout, alignment selection and a multiset command. Its default root-only
layout regenerates **both original PMU winner cores byte-for-byte**.
Source: [`check_artifacts.py`](raw/layout2/check_artifacts.py).

[observed] These bases retain helpers, unlike PMU's inlined roots. The same
planner runs separately over **all 18 functions**, retaining function order
and each function's entry block. A `bl` keeps its target and falls through
to its return continuation; a displaced continuation receives an explicit
jump. Conditions are complemented only to preserve the original successors.
Every edge weight resolves by flow conservation: **zero estimated weights**
in all three bases. There is no register allocation, cloning, value
numbering, instruction scheduling, table change or non-control rewrite.
Sources: `*-trace-layout*-images.json`, `artifact-checks.json`.

[observed] V2 did not require a new disassembler. Reused V2PROMO's labeled
round trip, assembled a separate `v2-copy`, and checked its **complete object
and linked 33,296-byte core** against the deployed pin
`f2821ad4d1a0ba8bc2c304db3b90a34c610c00fdf5e5c9f6ee9ae92b56d7c7cf`.
It contains **8,246 code words and 312 pool/padding bytes**. The ordinary
GAP wrapper is explicitly unproved. The separate `d-s4v2` timing control is
the existing deployed harness retained as `raw/v2clang/bins/proved-v2`.
Sources: `v2-core-linked.json`, `v2-copy-images.json`, and the unchanged
[deployment manifest](../image/s4v2/lexer-image.json).

[observed] Before each timing, `experiments.py verify` checks the requested
spans and expected goldens, and pins executable hashes. The final set is
**14 executables**, including five controls: **4,802 candidate/input span
comparisons**, zero differences/failures, and **448/448 expected golden
projections**. The nine layout variants account for **3,087** of those span
comparisons. One control comparison is arm (c) against itself.
Sources: `{m1,m2,alignment,chain}-checked.json` and their verification logs.

[observed] The requested multiset check passes for **all nine layouts**:
after excluding branches, labels and directives/alignment, each retains
exactly **3,400 / 2,751 / 7,391 non-branch instructions** for ranges,
loop-global and V2 respectively. A separate checker also preserves each
block's non-control instruction sequence, checks both successors (including
complements and inserted jumps), call targets and return continuations,
and checks the complete linked core against its object. All **8,436 block
instances** pass. Pools remain **312 / 824 / 312 bytes**, and all nine
cores have zero SP instructions. These are checks, not a machine theorem.
Sources: `final-multiset-check.json`, `artifact-checks.json`.

## Interleaved timings

[observed] All sessions use unchanged `bench/run.mjs`, **nine rotating rounds,
50 calls per process, five warmups, batch one, `--unofficial`**. Each has
11 executables. `final-2` reverses `final-1`; `chain-2` reverses `chain-1`.
The second pair adds the stronger alignment probe while repeating all
three plain layouts and their controls. All **396/396 rows** have matching
outputs and verified executable hashes. No build, verification or counter
run was concurrent with timing. Other lanes share Studio B; no official
performance claim is made.

[observed] Ordinary layout medians, ms; percentages are elapsed reductions
against the base in that same session. Every session is retained.

| Session | arm (c) | parity-ranges base → layout | Gain | loop-global base → layout | Gain | V2 copy base → layout | Gain |
|---|---:|---:|---:|---:|---:|---:|---:|
| final-1 | 3.0217 | 4.0844 → 3.4108 | 16.49% | 3.8366 → 3.1709 | 17.35% | 8.4133 → 8.1273 | 3.40% |
| final-2, reversed | 2.9730 | 4.0216 → 3.3783 | 16.00% | 3.7864 → 3.0891 | 18.41% | 8.3343 → 8.0288 | 3.67% |
| chain-1 | 2.9575 | 4.0952 → 3.3815 | 17.43% | 3.8104 → 3.1490 | 17.36% | 8.4908 → 8.1623 | 3.87% |
| chain-2, reversed | 2.9948 | 4.0753 → 3.4020 | 16.52% | 3.8454 → 3.1070 | 19.20% | 8.4326 → 8.1686 | 3.13% |

[observed] Ratios across those four sessions, each computed within its own
session; complete per-session ratios and process min–max ranges are in
`results.json`.

| Target | Base / arm (c) | Layout / arm (c) | Layout / same-wrapper base |
|---|---:|---:|---:|
| Route (b): parity-ranges | 1.352–1.385× | **1.129–1.143×** | **0.826–0.840×** |
| Identifier-table control: loop-global | 1.270–1.288× | **1.037–1.065×** | **0.808–0.826×** |
| Exact V2 words: v2-copy | 2.784–2.871× | **2.690–2.760×** | **0.961–0.969×** |

[observed] The unchanged deployed `d-s4v2` harness measures
**8.5488 / 8.3505 / 8.4461 / 8.4863 ms**, **2.809–2.856× c**.
Layout's unproved V2 copy is **0.951 / 0.961 / 0.966 / 0.963×** that
control. The unchanged ordinary copy itself is **0.984 / 0.998 / 1.005 /
0.994×** the deployed harness. The isolated layout gain uses the same
ordinary wrapper, avoiding attribution of this wrapper/code-placement and
measurement difference to layout. Median same-round layout/base ratios in
the first pair are **0.846 / 0.842 ranges**, **0.817 / 0.814 loop-global**,
and **0.962 / 0.960 V2**.

## What changed in the instruction stream

[observed] Reconstructed dev counts below exclude unchanged calls/returns
from the taken-branch columns. Instruction totals include the entire core.
No new hardware miss, bubble or stall counters were collected. These are
exact software-flow counts from the base profiles, not misprediction counts.
Sources: `results.json` accounting, original `gap-*-{blocks.json,counts.txt}`.

| Base | Inverted conditions | Removed / added static jumps | Dynamic instructions before → after | Reduction | Taken intrafunction branches before → after |
|---|---:|---:|---:|---:|---:|
| parity-ranges | 127 | 19 / 72 | 78,167,029 → 77,137,409 | 1.317% | 10,812,255 → 5,078,467 |
| loop-global | 122 | 19 / 71 | 60,587,400 → 59,557,780 | 1.699% | 9,906,811 → 4,623,080 |
| V2 words | 126 | 155 / 24 | 216,101,350 → 212,386,797 | 1.719% | 14,105,032 → 5,212,272 |

[observed] Taken branches fall **53.0% / 53.3% / 63.0%**, respectively.
For both route controls, the scanner contributes **798,779** of the
**1,029,620** removed dynamic instructions; the root contributes **182,449**.
V2 removes **3,714,553 instructions**, including **1,920,263 root**,
**950,380 scanner**, and **519,482 emit** instructions. All of these
instruction deltas are changes in unconditional jumps. Conditional execution
counts and non-control work remain unchanged under the preserved block flow.

[inferred] This is consistent with PMU's control-flow delivery explanation
for the route controls, but not a universal ~20% law. V2 removes more taken
branches in absolute terms, yet retains **212.4 M instructions**, versus
**77.1 M / 59.6 M** on the other layouts. Removed taken branches per 1,000
original instructions are only **41.2 V2**, versus **73.4 ranges / 87.2
loop-global**.

[inferred] *Review correction:* dilution does **not** explain V2's small
gain. Scaling the route images' ~16.5% by 41.2/73.4 predicts about 9%,
against an observed 3.1–3.9%. Each removed taken branch coincides with
about 0.12 ns saved on `parity-ranges` but about 0.03 ns on V2. Why V2's
removed branches matter less is **unexplained**. These counts do not establish which dependency,
prediction or pipeline effect limits V2, and cannot assign a causal cycle
share. In particular, a 63% reduction in taken branches is not evidence
of a 63% reduction in branch misses.

## Alignment probe

[observed] Initially used PMU's **100,000 visits** threshold on the new
chain heads and aligned qualifying heads to 32 bytes. No head qualifies
on the two route controls: their `-align32` cores are **byte-identical**
to plain layout. On V2, two heads qualify (`emit`, `ident_end`); elapsed
changes are **+0.16% / −0.26%** against plain layout. The route rows in
that first probe are no-op controls, not evidence that changing alignment
has no effect.

[observed] A second cheap probe selects heads whose **whole chain sums to
at least 100,000 block visits**, preserving the same layout order. It aligns
**12 / 11 / 15 heads** on ranges/loop-global/V2. All three cores change.
Resolved dev flow through padding between chains is zero; branches enter
after padding. Thus the dynamic instruction accounting above remains valid
on this dev workload. This does not assert zero executed padding for every
possible input.

| Chain-work alignment, 32 bytes | chain-1 plain → aligned ms | Change | chain-2 plain → aligned ms | Change |
|---|---:|---:|---:|---:|
| parity-ranges | 3.3815 → 3.3823 | +0.02% | 3.4020 → 3.4507 | +1.43% |
| loop-global | 3.1490 → 3.0568 | −2.93% | 3.1070 → 3.1239 | +0.54% |
| V2 words | 8.1623 → 8.3273 | +2.02% | 8.1686 → 8.2830 | +1.40% |

[inferred] There is **no repeatable extra alignment win**. Retain plain
layout as the measured endpoint. Broader boundary searches, 16/64-byte
alignment and held-out tuning were not performed.

## Prospective proved endpoint

[inferred] **Conditional arithmetic, not a forecast** (revised after
review). The layout factor is a property of the words, not of route (b).
The same planner bought 0.826–0.840× on `parity-ranges` but only
0.961–0.969× on V2. The proved route-(b) image will be emitted by the
proved pipeline, not copied from `gap-parity-ranges.s`. So:

- **If** it keeps a 1.35–1.4× base **and** reproduces `parity-ranges`'
  factor, proved route (b) plus proved layout lands near **1.12–1.18× c**.
- **If** its layout payoff is V2-like, the endpoint stays near **1.30–1.36×**.

Which applies can only be measured on that image: an unproved layout of
the route-(b) image once sc-inline and its successors emit it.

PMU's layout price, as corrected after review, is a borrowed **10–26 h
floor**, plausibly up to about 4× that. It is not a derivation. Adding it
to decision 18's **45–125 h** is arithmetic, not a newly priced total.
The checker must cover function entries, call continuations, condition
complements, fallthrough/jump changes, NZCV, PC/ADR relocation, literal
bytes, public memory and ABI. A profile remains a performance input, not
a correctness premise. The exact proved route's code, shared-machine noise
and official Studio A results can move the endpoint. This does not price
REGSTATE's global allocator, whole-graph cloning, value numbering or scheduling.

## Reproduction, checks and handoff

[observed] New maintained changes: this report and the extension to
`raw/pmu/experiments.py`. New ignored material under `raw/layout2/` comprises
three plain layouts, six alignment variants, the exact V2 copy, their objects
and assemblies, four copied controls, checks, four timing sessions,
`summarize.py`, `check_artifacts.py`, `source_checks.py`, manifests and rerun
scripts. Earlier summaries are preserved under `initial-analysis/`.
Original PMU timing evidence and all original base inputs remain unchanged.

[observed] **All eight new variants that beat their base by >2% in any
session** have a command in [`winners.json`](raw/layout2/winners.json).
This includes the two byte-identical alignment controls; it does not imply
they improve on plain layout. The ninth layout, V2 chain-work alignment,
does not beat its base by >2%; it remains in the full 14-binary inventory.
[`SHA256SUMS`](raw/layout2/SHA256SUMS) pins binaries, assemblies, objects,
sources, accepted checks, profile accounting, the deployed V2 pin and the
dev concatenation. These are reproducibility data, not receipts.

[observed] After transferring the complete bundle, run from the repository
root on quiet Studio A:

```sh
sh showcase/lexer/arm-d/experiments/raw/layout2/rerun-interleaved.sh
# Or run the guarded individual winner comparisons:
sh showcase/lexer/arm-d/experiments/raw/layout2/rerun-winners.sh
```

[observed] Both scripts check hashes and preflight every output path, including
symlinks, before timing. Individual commands repeat those guards. They omit
`--unofficial` for Studio A; every local timing used it. Existing timing
evidence is never overwritten. The full rerun reverses all 14 binaries in
session two; V2 winner comparisons include both V2 controls.

[observed] Commands actually executed, with `E=showcase/lexer/arm-d/experiments`,
`P=$E/raw/pmu/experiments.py`, `D=$E/raw/layout2`, and
`PYTHONDONTWRITEBYTECODE=1`. Exact build/check/timing subprocess arguments
are in `raw/layout2/commands.jsonl`. Construction uses
`--out-dir "$D" --deps-dir showcase/lexer/arm-c/target/release/deps`;
verification, multisets and timing use `--out-dir "$D"`.

| Command / family | Result |
|---|---|
| `python3 "$P" layout parity-ranges loop-global --all-functions`; `copy-v2`; `layout v2-copy --all-functions --label v2` | Three layouts and an ordinary V2 base build; complete V2 object/linked bytes match the deployed pin. |
| `layout parity-ranges loop-global v2-copy --all-functions --alignment 32 --label alignment`; same with `--alignment-hotness chain --label chain` | Six alignment images build. |
| `verify arm-c parity-ranges loop-global parity-ranges-trace-layout loop-global-trace-layout --label m1` | 5 × 343 span comparisons, 160 expected goldens pass. |
| `verify d-s4v2 v2-copy v2-copy-trace-layout --label m2` | 3 × 343 spans, 96 expected goldens pass. |
| `verify parity-ranges-trace-layout-align32 loop-global-trace-layout-align32 v2-copy-trace-layout-align32 --label alignment` | 3 × 343 spans, 96 expected goldens pass. |
| Same three names suffixed `-chain`, `--label chain` | 3 × 343 spans, 96 expected goldens pass. |
| `multiset ... --label m1`; `multiset v2-copy-trace-layout --label m2`; `multiset --label all`; `multiset --label final` | 2, 1, 6, then all 9 layout multisets pass. |
| `bench ... --unofficial --label final-1/final-2/chain-1/chain-2` | 396/396 rows pass, two forward/reversed pairs, counts and executable bindings reconcile. |
| `python3 "$D/summarize.py"` | 14 accepted hashes, every timing row and rotation, zero unresolved profile edges and zero dev flow through aligned chain-boundary padding reconcile; eight winners bundled. |
| `python3 "$D/check_artifacts.py"` | Nine linked/pool/no-SP and block/CFG checks pass; two original PMU cores reproduce byte-for-byte; 16/16 individual winner file/symlink guards pass. |
| Temporary Node-stub probes of both full-session output paths | 4/4 file/dangling-symlink refusals before any Node process; `preflight-checks.json`. |
| `shasum -a 256 -c "$D/SHA256SUMS"`; `sh -n` separately on both rerun scripts | 61/61 artifact hashes and both shell scripts pass. |
| `python3 "$D/source_checks.py"`; `git diff --check`; protected-path `git diff --exit-code` | Source/report checks and preservation checks pass; gate result and final timestamps recorded below. |

[observed] Construction/debug failures were not timed: the first extraction
shadowed assembly text with a terminal instruction; the copied tree lacked
the original common-library build directory; Python 3.9 lacks
`Counter.total`. Fixed those and reran the complete checks. An artifact
check during bundle regeneration found its not-yet-regenerated winner
manifest; all preceding core checks passed and the final full check was
rerun. A summary assertion incorrectly expected all nine variants to win;
V2 chain alignment is below the threshold. Corrected the assertion and
retained the earlier summary products. No span check failed or expected
output was changed.

[observed] A temporary Node-stub test also caught a wrapper preflight issue:
shell `set -e` does not stop at an early failed command in an AND list.
Added explicit `|| exit 1` to every preflight list, fixed the generator,
and rechecked both session paths against files and dangling symlinks.
The stub recorded no real timing; the final preflight stops before any Node
process. Prior inventory contents are preserved with the earlier summaries.

[observed] Staging is forbidden in this lane. `npm run check` sees tracked
files; the orchestrator must rerun it after adding this report. The explicit
source check covers the report and all four new/changed Python sources now.

[inferred] Choices beyond the brief: apply the same algorithm independently
to every retained function; retain the exact ordinary V2 copy alongside its
deployed harness; use the existing warm arm-c harness dependency directory;
probe 32-byte alignment only, with two explicit hotness definitions; repeat
the whole controls/plain-layout set for alignment; add block/CFG, linked-byte
and pool checks; retain every timing and the no-op controls. No proof or
acceptance decision was made. All requested experiment targets were completed;
remaining work is official Studio A timing and any subsequently authorized
proof layer or hardware-counter study.

## Milestones

[observed] UTC `date -u` timestamps on 2026-10-27, also retained in
`raw/layout2/milestones.txt`; hard stop **19:20:38Z**:

| Milestone | UTC |
|---|---|
| Start | **17:20:38Z** |
| M1: both route bases laid out, spans/goldens/multisets checked | **17:24:15Z** |
| M2: exact V2 copy and layout checked | **17:25:00Z** |
| M3: first forward/reversed pair timed | **17:28:10Z** |
| M3 supplement: chain-work alignment pair timed | **17:36:38Z** |
| M4: report written, repository gate passed | **17:42:55Z** |

[observed] `npm run check` passes in **6.88 s**: seven budget categories,
**22/22 caps regressions**, issue formatting, **129 LLP documents / 4,781
references / 7,224 tracked files**, zero errors or unchecked references.
All M1–M4 work is complete; official reruns and proofs remain external follow-up.

[observed] End: **2026-10-27T17:43:36Z**; elapsed **22.97 minutes**,
within the two-hour limit. No commit or index change was made.

## Review fixes

[observed] Grok 4.7 and GPT-6.1 Sol reviewed commit 49c6c136 blind
(`llp/reviews/0002.003.001-s4-search-record.layout2.*`). Neither found a
fidelity or measurement defect. Both regenerated or rechecked the layouts.
Both confirmed `v2-copy` equals the deployed V2 pin, and both reconciled
the 396 timing rows. The orchestrator fixed every finding:

- **Grok, medium; Sol, the same point as a caveat.** The 1.12–1.18×
  endpoint treated one assembly's layout factor as a property of route (b).
  The projection is now stated as conditional arithmetic with both branches
  (1.12–1.18× or about 1.30–1.36×). It names the measurement that decides
  between them.
- **Grok, low.** Dilution does not explain V2's small gain (it predicts
  about 9%, not 3–4%). The explanation is withdrawn, and the cause is
  marked unexplained.
