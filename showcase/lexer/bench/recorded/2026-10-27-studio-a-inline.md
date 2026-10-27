# Route (b) layer 1: the proved inline image (Studio A, 2026-10-27)

**Status:** Recorded measurement; `inline` is **proved**, `inline-promoted` is unproved
**Author:** orchestrating agent (Claude Opus 5.5)
**Date:** 2026-10-27 UTC

[observed] This is the official timing for route (b) layer 1
([INLINE.md](../../../../validator-inline/INLINE.md), LLP 0002.003.001 §7.6).

**What is proved.** `inline/bin/inline` runs the image that
`SInline.lexer_inline_recipe_refines : Refines lexerS3 inlineRecipeImage.toArtifact`
proves. That image is V2's program with its helper calls inlined at the IR
level, compiled through the proved recipe compiler. It is 9,045 words. Its
bytes `validator-inline/raw/inline/inline.bin` have SHA-256
`891e7d97ec0309c198bc34e0e5fe93773d4ecf72a630532a3e3d25273505084c`, which
`SInline/ImageCheck.lean` pins. The orchestrator found those exact 36,180
bytes inside the timed binary at offset 275,056. V2's words sit at the same
offset inside `inline/bin/v2`.

**What is not proved.** `inline-promoted` is the lane's unproved preview of
the next route-(b) layer, private-home promotion. It is shown for planning
only and receives no receipt.

The three binaries were copied to Studio A with scp; their hashes match
Studio B (3/3).

[observed] **Checks before timing.** The orchestrator ran `same-spans.mjs`
on Studio B for `v2`, `inline`, `inline-promoted` and the GAP-harness
clang build. Each of the following showed 0 differing files and 0 execution
failures:

- 310 dev files;
- **310 held-out files**;
- `dev-accepted.cat`, `dev.cat`, `heldout-accepted.cat` and `heldout.cat`.

On Studio A, all five timed arms were span-equal on both accepted
concatenations (`inline/spans.txt`).

Machine: Apple M5 Ultra, 256 GiB, macOS 27.0.1, node v24.21.0; lima VM
stopped. Start and end, with load:

    2026-10-27T22:10:59Z
    15:10  up 5 days, 30 mins, 1 user, load averages: 1.25 1.30 1.42
    2026-10-27T22:11:43Z
    15:11  up 5 days, 31 mins, 1 user, load averages: 1.18 1.28 1.41

SHA-256 on Studio A:

    52dc92b6a7d3d6f20ed0ce14392dd9cb7d4d9d73c42d4a55a0a4b62a61b633cf  inline/bin/inline
    0ab7d676d987f4facfca6679186122fb5ea1137efb87f4659f5f16b7f17fa465  inline/bin/inline-promoted
    486f3506caeb218c146534e095212ecdfa314991ed0ffd1bcd57e1b9cddacf9c  inline/bin/v2

Commands, in `~/laser-bench/lexer`. `$F` lists the five arms in the
table's order, and `$R` lists them reversed:

    node run.mjs $F --input inputs/dev-accepted.cat --rounds 9 --iters 50 --warmup 5 --out inline/dev-1.jsonl
    node run.mjs $R --input inputs/dev-accepted.cat --rounds 9 --iters 50 --warmup 5 --out inline/dev-2.jsonl
    node run.mjs $F --input inputs/heldout-accepted.cat --rounds 9 --iters 50 --warmup 5 --out inline/heldout-1.jsonl

[observed] All 135/135 runs exited 0. Each consumed the whole input with
0 refusals. Each cell gives the median of nine round medians in ms, then
[min–max], then the ratio to the same session's `c-O3`. Raw rows:
[2026-10-27-studio-a-inline.jsonl](2026-10-27-studio-a-inline.jsonl)
(field `session`).

| Arm | dev, session 1 | × c | dev, session 2 (reversed) | × c | held-out | × c |
|---|---:|---:|---:|---:|---:|---:|
| c-O3 (recorded arm (c)) | 2.699 [2.684–3.042] | 1.000 | 2.708 [2.681–2.778] | 1.000 | 1.934 [1.919–1.971] | 1.000 |
| d-s4v2 (proved V2, recorded) | 7.594 [7.566–8.276] | 2.814 | 7.592 [7.566–7.608] | 2.803 | 5.462 [5.448–5.475] | 2.824 |
| v2 (proved V2 words, lane harness) | 7.582 [7.557–8.212] | 2.809 | 7.579 [7.564–7.585] | 2.799 | 5.458 [5.444–5.549] | 2.822 |
| **inline (proved, route (b) layer 1)** | **6.770 [6.754–7.312]** | **2.509** | **6.762 [6.730–6.779]** | **2.497** | **4.897 [4.886–5.022]** | **2.532** |
| inline-promoted (unproved preview of promotion) | 4.874 [4.861–5.284] | 1.806 | 4.860 [4.841–4.900] | 1.795 | 3.480 [3.474–3.491] | 1.799 |

[observed] The lane's `v2` harness times within 0.2% of recorded `d-s4v2`.

[inferred] Readings:

- **A second proved image, faster than V2.** The proved `inline` image is
  **2.497–2.532×** arm (c), against V2's 2.803–2.824×. That is
  **0.891–0.897× V2's time**, about 10.5% faster, and held-out matches dev.
- **The next layer is worth much more.** Unproved `inline-promoted` is
  **1.795–1.806×** arm (c), 0.64× V2. That is what route (b)'s promotion
  layer would buy if proved at the same speed.
