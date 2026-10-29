# Route (b) layer 2: the proved promotion-only image (Studio A, 2026-10-28)

**Status:** Recorded measurement; `promotion-only` is **proved**, `promotion-clean` is unproved
**Author:** orchestrating agent (Claude Opus 5.5)
**Date:** 2026-10-28 UTC

[observed] This is the official timing for route (b) layer 2
([PROMOTE.md](../../../../validator-promote/PROMOTE.md), LLP 0002.003.001 §7.8).

**What is proved.** `promote/bin/promotion-only` runs the image that
`SPromote.lexer_promoted_refines : Refines lexerS3 promotedImage.toArtifact`
proves. That image is the proved layer 1 inline image with ordinary
private-home register promotion. An untrusted allocator proposes the
placement, and a Lean checker validates it. The image is 9,063 words and
has no forwarding, dead-code or layout pass. Its bytes
`validator-promote/raw/promote/promotion-only.bin` have SHA-256
`a9fd84d5ef53959f37470ea4bd7293bbd264f76ee5848a0d46f280c52622159a`, which
`SPromote/ImageCheck.lean` pins. The orchestrator found those exact
36,252 bytes once inside the timed binary, at offset 275,056. That is the
offset layer 1's words occupy in `inline/bin/inline`.

**What is not proved.** `promotion-clean` adds the forwarding and dead-code
cleanup passes, with no block layout. It is the target of the next step,
stage 2b. It is shown for planning only and receives no receipt.

`inline/bin/inline` is the binary recorded on 2026-10-27
([2026-10-27-studio-a-inline.md](2026-10-27-studio-a-inline.md)), still on
Studio A with SHA-256 `52dc92b6…`, identical to the lane's `bins/inline`.
The two new binaries were copied to Studio A with scp. Their hashes match
Studio B (2/2):

    b7eeb36665398619e08e63c20fd1c401ac728890511ce8146ef02eb6129ff4ea  promote/bin/promotion-only
    9f222580347054381cf6f71a6ed2463008533c55c8b77cb7648212f37658d863  promote/bin/promotion-clean

[observed] **Checks before timing.** On Studio B the orchestrator ran
`same-spans.mjs` for `arm-b`, `inline`, `promotion-only` and
`promotion-clean`. Each of the following showed 0 differing files and 0
execution failures:

- 310 dev files;
- **310 held-out files**;
- `dev-accepted.cat`, `dev.cat`, `heldout-accepted.cat` and `heldout.cat`.

On Studio A, all five timed arms were span-equal on both accepted
concatenations (`promote/spans.txt`).

Machine: Apple M5 Ultra, macOS 27.0.1, node v24.21.0. laser-d1, the
other session using the machine, confirmed beforehand that Studio A was
idle. Start and end, with load:

    2026-10-28T11:31:25Z
    4:31  up 5 days, 13:50, 1 user, load averages: 1.20 1.55 1.71
    2026-10-28T11:32:07Z
    4:32  up 5 days, 13:51, 1 user, load averages: 1.42 1.56 1.71

Commands, in `~/laser-bench/lexer` (`promote/run.sh`). `$F` lists the five
arms in the table's order, and `$R` lists them reversed:

    node run.mjs $F --input inputs/dev-accepted.cat --rounds 9 --iters 50 --warmup 5 --out promote/dev-1.jsonl
    node run.mjs $R --input inputs/dev-accepted.cat --rounds 9 --iters 50 --warmup 5 --out promote/dev-2.jsonl
    node run.mjs $F --input inputs/heldout-accepted.cat --rounds 9 --iters 50 --warmup 5 --out promote/heldout-1.jsonl

[observed] All 135/135 runs exited 0. Each consumed the whole input with
0 refusals. Each cell gives the median of nine round medians in ms, then
[min–max], then the ratio to the same session's `c-O3`. Raw rows:
[2026-10-28-studio-a-promote.jsonl](2026-10-28-studio-a-promote.jsonl)
(field `session`).

| Arm | dev, session 1 | × c | dev, session 2 (reversed) | × c | held-out | × c |
|---|---:|---:|---:|---:|---:|---:|
| c-O3 (recorded arm (c)) | 2.718 [2.685–2.815] | 1.000 | 2.725 [2.677–2.884] | 1.000 | 1.931 [1.919–1.975] | 1.000 |
| d-s4v2 (proved V2, recorded) | 7.593 [7.580–8.153] | 2.794 | 7.584 [7.570–7.861] | 2.783 | 5.481 [5.452–5.647] | 2.838 |
| inline (proved, route (b) layer 1) | 6.761 [6.751–6.794] | 2.488 | 6.775 [6.754–6.790] | 2.486 | 4.899 [4.883–5.082] | 2.537 |
| **promotion-only (proved, route (b) layer 2)** | **5.972 [5.959–6.171]** | **2.198** | **5.976 [5.954–6.028]** | **2.193** | **4.287 [4.267–4.297]** | **2.220** |
| promotion-clean (unproved, stage 2b target) | 5.004 [4.954–5.140] | 1.841 | 4.986 [4.954–5.024] | 1.830 | 3.562 [3.551–3.575] | 1.844 |

[observed] `inline` reproduces its 2026-10-27 recording (2.497–2.532×) to
within 0.5%.

[inferred] Readings:

- **A third proved image, the fastest so far.** The proved `promotion-only`
  image runs at **2.193–2.220×** arm (c). That is **0.875–0.883×** the
  proved inline image's time, about 12% faster, and **0.78–0.79×** V2's.
  Held-out matches dev.
- **Stage 2b is worth about as much again.** Unproved `promotion-clean` runs
  at **1.830–1.844×** arm (c), which is 0.83–0.84× promotion-only. That is
  what proving the forwarding and dead-code passes would buy, with block
  layout still excluded.
