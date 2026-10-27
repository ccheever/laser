# Block-layout record (Studio A, 2026-10-27)

**Status:** Recorded measurement of **unproved** images; no receipts
**Author:** orchestrating agent (Claude Opus 5.5)
**Date:** 2026-10-27 UTC

[observed] This is the official timing for
[PMU.md](../../arm-d/experiments/PMU.md). The two `pmu/bin/*-trace-layout`
binaries are the lane's winners, listed in
`raw/pmu/WINNERS.SHA256SUMS`, and were copied to Studio A with scp. The
three `regstate/bin/*` binaries are the ones already timed in the
[registers record](2026-10-27-studio-a-regstate.md). `bin/c-O3` (recorded
arm (c)) and `bin/d-s4v2` (proved V2) are the rec4/rec5 binaries. All five
experiment hashes on Studio A match Studio B. Only `d-s4v2` is proved.
Unproved images never receive receipts ([SEARCH.md](../../../SEARCH.md)).

[observed] **Checks before timing.** The orchestrator ran `same-spans.mjs`
on Studio B for `arm-c`, `tables-scavenge` and both winners. Each of the
following showed 0 differing files and 0 execution failures:

- 310 dev files;
- **310 held-out files**;
- `dev-accepted.cat`, `dev.cat`, `heldout-accepted.cat` and `heldout.cat`.

On Studio A, all seven timed arms were span-equal on both accepted
concatenations (`pmu/spans.txt`).

[observed] **Layout only.** Each winner differs from its base by layout
alone. Branches, labels and alignment directives were set aside; the
remaining instructions form identical multisets between the base and the
winner's assembly:

- `raw/regstate/gap-tables-scavenge.s` against `raw/pmu/experiments/tables-scavenge-trace-layout.s`: 3,739 instructions;
- the `ranges-predicates` pair: 3,717 instructions.

The remaining data directives are also identical.

[observed] **The layout profile came from dev edge counts.** The held-out
split was used only for checking and for the third session. Nothing was
tuned on it.

Machine: Apple M5 Ultra, 256 GiB, macOS 27.0.1, node v24.21.0; lima VM
stopped. Start and end, with load:

    2026-10-27T17:18:02Z
    10:18  up 4 days, 19:37, 1 user, load averages: 1.15 1.09 1.24
    2026-10-27T17:18:40Z
    10:18  up 4 days, 19:38, 1 user, load averages: 1.08 1.08 1.23

SHA-256 on Studio A:

    82e38aabebe827ac37244bbef8ab7f608dd70e1323111c06d9f8a843df45e04c  pmu/bin/ranges-predicates-trace-layout
    b4448931a47cc85cfdd5c0df060fa0ab9918a2365475689b5e5b0ad2cc5e8cc9  pmu/bin/tables-scavenge-trace-layout
    9a9bb17c56a4b900ea3b860fb91e6cd4c5b796d7b8930459ceb5b51193c395a6  regstate/bin/arm-c
    330e7a970c4444dbb669e83c516ef9cd986cf4170dc2b2a6931716b795e029a1  regstate/bin/tables-scavenge
    47fd7a911e4dd56e31acb23c8c1ed1c3a5db2e4d5aa5e6806b9f8dfeca4ce585  regstate/bin/ranges-predicates

Commands, in `~/laser-bench/lexer`. `$F` lists the seven arms in the
table's order, and `$R` lists them reversed:

    node run.mjs $F --input inputs/dev-accepted.cat --rounds 9 --iters 50 --warmup 5 --out pmu/dev-1.jsonl
    node run.mjs $R --input inputs/dev-accepted.cat --rounds 9 --iters 50 --warmup 5 --out pmu/dev-2.jsonl
    node run.mjs $F --input inputs/heldout-accepted.cat --rounds 9 --iters 50 --warmup 5 --out pmu/heldout-1.jsonl

[observed] All 189/189 runs exited 0. Each consumed the whole input with
0 refusals. Each cell gives the median of nine round medians in ms, then
[min–max], then the ratio to the same session's `c-O3`. Raw rows:
[2026-10-27-studio-a-pmu.jsonl](2026-10-27-studio-a-pmu.jsonl) (field
`session`).

| Arm | dev, session 1 | × c | dev, session 2 (reversed) | × c | held-out | × c |
|---|---:|---:|---:|---:|---:|---:|
| c-O3 (recorded arm (c)) | 2.691 [2.682–2.741] | 1.000 | 2.689 [2.675–2.701] | 1.000 | 1.929 [1.916–1.983] | 1.000 |
| d-s4v2 (proved V2) | 7.580 [7.574–7.610] | 2.817 | 7.585 [7.576–7.611] | 2.821 | 5.459 [5.448–5.489] | 2.829 |
| arm-c (GAP harness) | 2.684 [2.666–2.799] | 0.998 | 2.680 [2.671–2.716] | 0.997 | 1.915 [1.902–1.936] | 0.993 |
| tables-scavenge (base) | 3.256 [3.203–3.302] | 1.210 | 3.218 [3.198–3.280] | 1.197 | 2.308 [2.285–2.346] | 1.196 |
| **tables-scavenge-trace-layout** | **2.562 [2.555–2.580]** | **0.952** | **2.561 [2.553–2.578]** | **0.952** | **1.808 [1.801–1.827]** | **0.937** |
| ranges-predicates (base) | 3.332 [3.295–3.474] | 1.238 | 3.316 [3.286–3.344] | 1.233 | 2.363 [2.346–2.378] | 1.225 |
| **ranges-predicates-trace-layout** | **2.662 [2.643–2.678]** | **0.989** | **2.651 [2.640–2.666]** | **0.986** | **1.865 [1.857–1.888]** | **0.967** |

[observed] The GAP-harness clang build (`arm-c`) matches recorded arm (c)
within 0.7%. Both bases reproduce the registers record: `tables-scavenge`
at 1.196–1.210×, `ranges-predicates` at 1.225–1.238×.

[inferred] Readings, all for unproved images:

- **Layout closes the gap.** Block layout alone takes `tables-scavenge`
  from about 1.20× to **0.937–0.952×** arm (c). It takes
  `ranges-predicates` from about 1.23× to **0.967–0.989×**. Both are below
  the brief's 1.1× bar, and the table image beats clang on both splits.
- **The win is not a dev overfit.** The layout profile came from dev edge
  counts, but the held-out ratios are as good as dev's or slightly better.
- **Mechanism.** PMU.md reports that taken branches fall from 9.91 M to
  4.62 M per call, with about 2% fewer instructions. No winner counter
  recording exists, so "fewer taken redirections" remains the leading
  explanation, not a measured cause.
