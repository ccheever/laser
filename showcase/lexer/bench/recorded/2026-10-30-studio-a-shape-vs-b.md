# The proved shaped image against arm (b) (Studio A, 2026-10-30)

**Status:** Recorded measurement; `shaped` is **proved**, arm (b) is not
**Author:** orchestrating agent (Claude Opus 5.5)
**Date:** 2026-10-30 UTC

[observed] The route-(b) records compared the proved images with arm (c)
only. This run puts the fastest proved image, `shaped`
(`SShape.lexer_shaped_refines`,
[2026-10-29-studio-a-shape.md](2026-10-29-studio-a-shape.md)), in the same
sessions as arm (b): hand-written Rust with NEON intrinsics
([../../arm-b/NOTES.md](../../arm-b/NOTES.md)), with no time limit on its
tuning.

**Binaries.** All five are the binaries of earlier records, unchanged on
Studio A:

    41754b8f31e94230c9a2a5476afd261ec17238091c6704c8a33def27b71c867e  bin/b
    e236a59f2a5bc404a1e6960bb4fce37d5f2a34b99419f53c2efd4dce1344753d  bin/c-O3
    b3aed4b54678021160b088ec959b6578c8af25827613e49a7cdb51223cc1a3b7  tune/bin/tuned
    ec5b63b3385b90e004abdaa319391a133656f098298ee12875f5604a9a72c32a  shape/bin/shaped
    6ae69307e99aa60585fac7fd3449afd8295f1d2620b1e356fa34d2039008a2ba  v2promo/bin/parity-ranges

`bin/b` and `bin/c-O3` match
[2026-10-26-studio-a-heldout-s5.md](2026-10-26-studio-a-heldout-s5.md).
`tuned` and `shaped` run the proved layer-3 and layer-4 images. `parity-ranges`
is the unproved endpoint control.

[observed] **Checks before timing.** `same-spans.mjs` on Studio A, all five
arms, `dev-accepted.cat` and `heldout-accepted.cat`: 2 files, 5 arms,
0 differing files, 0 execution failures.

Machine: Apple M5 Ultra, macOS 27.0.1. Studio A was **not idle**. The run
waited 30 minutes for the one-minute load to fall below 2.5. It did not
fall, so the run started at a load of 3.87. The one-minute load stayed
between 3.54 and 3.87 from 16:04:56Z to 16:05:31Z.

Commands, in `~/laser-bench/lexer` (`shape-b.sh`). `$F` lists the arms in
the order above. `$R` lists them reversed:

    node run.mjs $F --input inputs/dev-accepted.cat --rounds 9 --iters 50 --warmup 5 --out shapeb/dev-1.jsonl
    node run.mjs $R --input inputs/dev-accepted.cat --rounds 9 --iters 50 --warmup 5 --out shapeb/dev-2.jsonl
    node run.mjs $F --input inputs/heldout-accepted.cat --rounds 9 --iters 50 --warmup 5 --out shapeb/heldout-1.jsonl
    node run.mjs $R --input inputs/heldout-accepted.cat --rounds 9 --iters 50 --warmup 5 --out shapeb/heldout-2.jsonl

[observed] All 180/180 runs consumed the whole input with 0 refusals. Each
cell gives the median of nine round medians in ms, then the ratio to the
same session's arm (b), then the ratio to arm (c). Raw rows:
[2026-10-30-studio-a-shape-vs-b.jsonl](2026-10-30-studio-a-shape-vs-b.jsonl)
(field `session`). `run.mjs` labels both proved arms `arm-d-UNVERIFIED-experiment`;
use the `binary` field to tell them apart.

| Arm | dev 1 | dev 2 (rev.) | held-out 1 | held-out 2 (rev.) |
|---|---:|---:|---:|---:|
| b (hand-written NEON Rust) | 1.680 · 1.000 · 0.540 | 1.676 · 1.000 · 0.531 | 1.209 · 1.000 · 0.531 | 1.204 · 1.000 · 0.524 |
| c-O3 (Laser through C, `clang -O3`) | 3.111 · 1.851 · 1.000 | 3.155 · 1.882 · 1.000 | 2.275 · 1.882 · 1.000 | 2.296 · 1.907 · 1.000 |
| parity-ranges (unproved control) | 4.290 · 2.553 · 1.379 | 4.284 · 2.556 · 1.358 | 3.031 · 2.507 · 1.332 | 3.051 · 2.535 · 1.329 |
| **shaped (proved, layer 4)** | **4.395 · 2.616 · 1.413** | **4.371 · 2.608 · 1.385** | **3.197 · 2.644 · 1.405** | **3.193 · 2.652 · 1.391** |
| tuned (proved, layer 3) | 4.932 · 2.935 · 1.586 | 4.911 · 2.931 · 1.557 | 3.546 · 2.932 · 1.558 | 3.514 · 2.919 · 1.531 |

[inferred] Readings:

- **The proved lexer runs at about 2.6× arm (b):** 2.61–2.65× in all four
  sessions, on dev and held-out alike. Forward and reversed orders agree
  within 1%.
- **The ratios to arm (c) reproduce the layer-4 record.** `shaped` runs at
  1.39–1.41× here, against 1.37–1.41× on 2026-10-29. Absolute times are
  about 8% higher than in that record's sessions, consistent with the
  higher load.
- **Arm (c) itself runs at 1.85–1.91× arm (b).** Most of the gap to arm (b)
  is between arm (c) and arm (b), not between the proved image and arm (c).
  Arm (c) compiles the same frozen algorithm with an optimizing compiler and
  no proof, so that part is not a cost of proving. Which of arm (b)'s
  differences it comes from (vector scans, fusions, indentation state,
  output stores, or code generation) has not been measured yet.
