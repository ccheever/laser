# Route (b) layer 4: the proved shaped image (Studio A, 2026-10-29)

**Status:** Recorded measurement; `shaped` is **proved**
**Author:** orchestrating agent (Claude Opus 5.5)
**Date:** 2026-10-29 UTC

[observed] This is the official timing for route (b) layer 4
([SHAPE.md](../../../../validator-shape/SHAPE.md), LLP 0002.003.001 §7.12).

**What is proved.** `shape/bin/shaped` runs the image that
`SShape.lexer_shaped_refines : Refines lexerS3 shapedImage.toArtifact` proves.

- **What it is.** The proved tuned image (layer 3) with one shape step:
  - four table-free ASCII letter/word dispatch regions replaced by
    arithmetic interval predicates;
  - the guarded root newline loop shortened from 15 words to 8.

  It has no block layout, scheduling, caching, caller-home reuse or tables.
- **Size.** The image is 6,105 words, of which 4,359 are code. 1,668 zero
  gap words keep the 309-byte pool at its earlier offset.
- **Pinned bytes.** `validator-shape/raw/shape/shaped.bin` has SHA-256
  `19a107f43d90f4a698555f82efd6f69f8974b2da8c0362fb749d348ef76a3480`, which
  `SShape/ImageCheck.lean` pins. The orchestrator found those exact 24,420
  bytes once inside the timed binary, at offset 275,056, where the earlier
  layers' images also sit.

**Comparison arms.** `bin/c-O3`, `bin/d-s4v2`, `inline/bin/inline`,
`promote/bin/promotion-only`, `promote/bin/promotion-clean`,
`tune/bin/tuned` and `v2promo/bin/parity-ranges` are the binaries of the
layer-3 record ([2026-10-29-studio-a-tune.md](2026-10-29-studio-a-tune.md)),
unchanged on Studio A. `tune/bin/tuned` runs the proved layer-3 image.

The two new binaries were copied to Studio A with scp. Their hashes match
Studio B (2/2):

    ec5b63b3385b90e004abdaa319391a133656f098298ee12875f5604a9a72c32a  shape/bin/shaped
    5b319c59364b37726016e81ce23d8088de5ef8e2ddc69c3180253fd28c3e606e  shape/bin/shaped-count

[observed] **Checks before timing.** On Studio B the orchestrator ran
`same-spans.mjs` for arm (c), `tuned`, `shaped` and `shaped-count`. Each
of the following showed 0 differing files and 0 execution failures:

- 310 dev files;
- **310 held-out files**;
- `dev-accepted.cat`, `dev.cat`, `heldout-accepted.cat` and `heldout.cat`.

On Studio A, all eight timed arms were span-equal on both accepted
concatenations in both sessions (`shape/spans.txt` and
`shape/r2-spans.txt`: 2 files, 8 arms, 0 differing).

Machine: Apple M5 Ultra, macOS 27.0.1, node v24.21.0. Studio A was **not
idle**: a browser used most of one core. Start and end of each session,
with load:

    session A  2026-10-29T22:19:24Z  load averages: 2.58 3.55 3.09
               2026-10-29T22:20:28Z  load averages: 2.81 3.42 3.07
    session B  2026-10-29T22:26:23Z  load averages: 2.15 2.90 2.99
               2026-10-29T22:27:26Z  load averages: 2.57 2.86 2.96

Session B waited until the one-minute load fell below 2.5.

Commands, in `~/laser-bench/lexer` (`shape-a.sh`, then `shape-a2.sh` with
`r2-` output names). `$F` lists the eight arms in the table's order, and
`$R` lists them reversed:

    node run.mjs $F --input inputs/dev-accepted.cat --rounds 9 --iters 50 --warmup 5 --out shape/dev-1.jsonl
    node run.mjs $R --input inputs/dev-accepted.cat --rounds 9 --iters 50 --warmup 5 --out shape/dev-2.jsonl
    node run.mjs $F --input inputs/heldout-accepted.cat --rounds 9 --iters 50 --warmup 5 --out shape/heldout-1.jsonl

[observed] All 432/432 runs exited 0. Each consumed the whole input with
0 refusals. Each cell gives the median of nine round medians in ms, then
the ratio to the same session's `c-O3`. Raw rows:
[2026-10-29-studio-a-shape.jsonl](2026-10-29-studio-a-shape.jsonl)
(field `session`: `a-dev-1` … `b-heldout-1`).

| Arm | A dev 1 † | A dev 2 (rev.) | A held-out | B dev 1 | B dev 2 (rev.) | B held-out |
|---|---:|---:|---:|---:|---:|---:|
| c-O3 (recorded arm (c)) | 2.828 · 1.000 | 2.945 · 1.000 | 2.014 · 1.000 | 2.881 · 1.000 | 2.776 · 1.000 | 2.176 · 1.000 |
| d-s4v2 (proved V2) | 7.908 · 2.796 | 8.315 · 2.824 | 5.760 · 2.860 | 8.123 · 2.819 | 7.973 · 2.873 | 6.117 · 2.812 |
| inline (proved, layer 1) | 7.579 · 2.680 | 7.439 · 2.526 | 5.095 · 2.529 | 7.284 · 2.528 | 7.122 · 2.566 | 5.720 · 2.629 |
| promotion-only (proved, layer 2a) | 6.714 · 2.374 | 6.546 · 2.223 | 4.438 · 2.204 | 6.411 · 2.225 | 6.224 · 2.242 | 5.012 · 2.304 |
| promotion-clean (proved, layer 2b) | 5.716 · 2.021 | 5.461 · 1.854 | 3.693 · 1.834 | 5.365 · 1.862 | 5.138 · 1.851 | 3.882 · 1.784 |
| tuned (proved, layer 3) | 4.924 · 1.741 | 4.613 · 1.567 | 3.164 · 1.571 | 4.501 · 1.562 | 4.344 · 1.565 | 3.310 · 1.521 |
| **shaped (proved, layer 4)** | **4.273 · 1.511** | **4.073 · 1.383** | **2.825 · 1.403** | **4.038 · 1.402** | **3.915 · 1.411** | **2.978 · 1.369** |
| parity-ranges (unproved endpoint control) | 4.273 · 1.511 | 3.997 · 1.357 | 2.717 · 1.349 | 3.957 · 1.373 | 3.847 · 1.386 | 2.912 · 1.339 |

† [observed] **Session A dev 1 is excluded from the readings.** Every
proved arm except V2 ran 8–14% slower relative to `c-O3` than in the
layer-3 record, including the unchanged `inline`, `promotion-clean` and
`tuned` binaries. Its round ranges are also wider (for example `c-O3`
2.711–3.244 ms). The other five sessions reproduce the layer-3 ratios of
the unchanged arms to within about 4%, except `inline` and
`promotion-only` in session B held-out (+4–5%), whose rounds also range
widely. `shaped` and `parity-ranges` tie at 4.273 ms in session A dev 1;
their other sessions differ.

[inferred] Readings, from the five included sessions:

- **The fastest proved lexer.** The proved `shaped` image runs at
  **1.38–1.41×** arm (c) on dev and **1.37–1.40×** on held-out.
  - It takes **0.88–0.90×** the time of the proved tuned image.
  - Held-out matches dev.
- **The gap to the unproved endpoint is mostly closed.** `parity-ranges`
  runs at 1.34–1.39×, so `shaped` is 2–4% slower than it. Layer 4 closes
  76–88% of each session's tuned → `parity-ranges` gap. The layer-4 design
  lane measured the remaining candidates (caching, scheduling, caller
  homes, interval fusions) at 0.03× or less each
  (`validator-shape/DESIGN.md`).
