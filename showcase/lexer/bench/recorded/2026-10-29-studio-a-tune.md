# Route (b) layer 3: the proved tuned image (Studio A, 2026-10-29)

**Status:** Recorded measurement; `tuned` is **proved**
**Author:** orchestrating agent (Claude Opus 5.5)
**Date:** 2026-10-29 UTC

[observed] This is the official timing for route (b) layer 3
([TUNE.md](../../../../validator-tune/TUNE.md), LLP 0002.003.001 §7.11).

**What is proved.** `tune/bin/tuned` runs the image that
`STune.lexer_tuned_refines : Refines lexerS3 tunedImage.toArtifact` proves.

- **What it is.** The proved cleaned image (layer 2b) with three
  instruction-recipe passes:
  - operand and result routing, with dead GP/flag writes removed;
  - indexed addressing;
  - NZCV flag branches.

  It has no block layout, scheduling, caller-home reuse or tables.
- **Size.** The image is 6,105 words, of which 4,419 are code. 1,608 zero
  gap words keep the 309-byte pool at its earlier offset.
- **Pinned bytes.** `validator-tune/raw/tune/tuned.bin` has SHA-256
  `1d99836c6885d4f59027925249aef8bcc1be303cf5ce0aaba5c8294d80d5428b`, which
  `STune/ImageCheck.lean` pins. The orchestrator found those exact 24,420
  bytes once inside the timed binary, at offset 275,056, where the earlier
  layers' images also sit.

**Comparison arms.**

- **Earlier recorded binaries.** `bin/c-O3`, `bin/d-s4v2`,
  `inline/bin/inline` and `promote/bin/promotion-only` are the binaries
  recorded earlier, still on Studio A.
- **`promote/bin/promotion-clean`** has SHA-256 `9f222580…`. It is the
  binary that runs the proved layer 2b image (LLP 0002.003.001 §7.10).
- **`v2promo/bin/parity-ranges`** is the unproved table-free endpoint
  control from 2026-10-27, SHA-256 `6ae69307…`. It is identical to the
  layer-3 lane's copy.

The two new binaries were copied to Studio A with scp. Their hashes match
Studio B (2/2):

    b3aed4b54678021160b088ec959b6578c8af25827613e49a7cdb51223cc1a3b7  tune/bin/tuned
    7ea99b88ee8a904966a4b1e5320fa3c5a73dac1fb766cd85d2b3d8d85b384a68  tune/bin/tuned-count

[observed] **Checks before timing.** On Studio B the orchestrator ran
`same-spans.mjs` for `arm-b`, the proved `promotion-clean`, `tuned` and
`tuned-count`. Each of the following showed 0 differing files and 0
execution failures:

- 310 dev files;
- **310 held-out files**;
- `dev-accepted.cat`, `dev.cat`, `heldout-accepted.cat` and `heldout.cat`.

On Studio A, all seven timed arms were span-equal on both accepted
concatenations (`tune/spans.txt`: 2 files, 7 arms, 0 differing).

Machine: Apple M5 Ultra, macOS 27.0.1, node v24.21.0. Studio A was otherwise
idle. Start and end, with load:

    2026-10-29T15:11:33Z
    8:11  up 6 days, 17:30, 1 user, load averages: 1.65 2.07 2.05
    2026-10-29T15:12:27Z
    8:12  up 6 days, 17:31, 1 user, load averages: 2.08 2.11 2.07

Commands, in `~/laser-bench/lexer` (`tune/tune-a.sh`). `$F` lists the seven
arms in the table's order, and `$R` lists them reversed:

    node run.mjs $F --input inputs/dev-accepted.cat --rounds 9 --iters 50 --warmup 5 --out tune/dev-1.jsonl
    node run.mjs $R --input inputs/dev-accepted.cat --rounds 9 --iters 50 --warmup 5 --out tune/dev-2.jsonl
    node run.mjs $F --input inputs/heldout-accepted.cat --rounds 9 --iters 50 --warmup 5 --out tune/heldout-1.jsonl

[observed] All 189/189 runs exited 0. Each consumed the whole input with
0 refusals. Each cell gives the median of nine round medians in ms, then
[min–max], then the ratio to the same session's `c-O3`. Raw rows:
[2026-10-29-studio-a-tune.jsonl](2026-10-29-studio-a-tune.jsonl)
(field `session`).

| Arm | dev, session 1 | × c | dev, session 2 (reversed) | × c | held-out | × c |
|---|---:|---:|---:|---:|---:|---:|
| c-O3 (recorded arm (c)) | 2.775 [2.692–2.897] | 1.000 | 2.719 [2.695–2.874] | 1.000 | 1.997 [1.919–2.030] | 1.000 |
| d-s4v2 (proved V2) | 7.675 [7.583–7.849] | 2.766 | 7.716 [7.563–7.822] | 2.838 | 5.549 [5.455–5.656] | 2.779 |
| inline (proved, layer 1) | 6.883 [6.742–7.018] | 2.480 | 6.961 [6.779–7.094] | 2.560 | 5.028 [4.884–5.068] | 2.518 |
| promotion-only (proved, layer 2a) | 6.086 [5.959–6.151] | 2.193 | 6.140 [5.978–6.368] | 2.258 | 4.392 [4.274–4.474] | 2.200 |
| promotion-clean (proved, layer 2b) | 5.125 [4.960–5.161] | 1.847 | 5.014 [4.980–5.133] | 1.844 | 3.594 [3.562–3.703] | 1.800 |
| **tuned (proved, layer 3)** | **4.244 [4.183–4.383]** | **1.529** | **4.330 [4.189–4.380]** | **1.593** | **3.089 [3.013–3.139]** | **1.547** |
| parity-ranges (unproved endpoint control) | 3.778 [3.666–3.794] | 1.361 | 3.716 [3.683–3.797] | 1.367 | 2.646 [2.630–2.798] | 1.325 |

[observed] The earlier proved arms reproduce their recordings to within
about 3%. In session 2, `c-O3` ran about 2% faster than in session 1, which
raises every session-2 ratio by the same factor.

[inferred] Readings:

- **The fastest proved lexer.** The proved `tuned` image runs at
  **1.53–1.59×** arm (c).
  - It takes **0.83–0.86×** the time of the proved cleaned image.
  - It takes **0.56×** the time of V2.
  - Held-out matches dev.
- **The unproved endpoint is 12–17% faster.** The table-free
  `parity-ranges` control runs at 1.33–1.37×. Its remaining difference
  mixes source shape, caller homes and scheduling. The layer-3 design
  lane priced the shape change at 20–40 lane-hours, and it would reopen
  the semantic proof (`validator-tune/DESIGN.md`).
