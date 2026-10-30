# NEON direct-scan splices of the proved shaped image (Studio A, 2026-10-30)

**Status:** Recorded measurement of an **unproved** experiment
**Author:** orchestrating agent (Claude Opus 5.5)
**Date:** 2026-10-30 UTC

[observed] [DSCAN.md](../../arm-d/experiments/DSCAN.md) (lane sc-dscan)
built four variants of the proved `shape` image. Each replaces scan loops in
the exact proved words with NEON scans that read 16 bytes at the cursor:
identifier runs (`dscan-ident`), ordinary quoted contents (`dscan-quote`),
the root newline search (`dscan-line`), or all three (`dscan-all`, 133
words changed). Every other word is unchanged. **No variant has a theorem
or a receipt.** This run times them on Studio A against the recorded arms.

**Binaries.** The first three are the recorded arms of
[2026-10-30-studio-a-shape-vs-b.md](2026-10-30-studio-a-shape-vs-b.md),
unchanged on Studio A. The rest were copied from lane sc-dscan with scp,
and their hashes matched (6/6):

    41754b8f31e94230c9a2a5476afd261ec17238091c6704c8a33def27b71c867e  bin/b
    e236a59f2a5bc404a1e6960bb4fce37d5f2a34b99419f53c2efd4dce1344753d  bin/c-O3
    ec5b63b3385b90e004abdaa319391a133656f098298ee12875f5604a9a72c32a  shape/bin/shaped
    8681b64122131d7b26154df510870c8aaa8464f19f181ea8533b113991f8fbe4  dscan/bin/shape-ctl
    b4098fae6d17ad243d343c02959ba6461794185e7a31826d8340a7450b3423e8  dscan/bin/dscan-ident
    6ef1eb80e837e0327cd47d0fd6bea071eb123af777eee1c469e979f91dffd091  dscan/bin/dscan-quote
    c1e1a99033bbb765f58c13ca28db9f153fe4a3948c1830efe10ef3c043f38a1a  dscan/bin/dscan-line
    ce769a3df39b4ab008397a38db6435f2e49aa8d9210557a7514970e24075bd4c  dscan/bin/dscan-all
    a5a23170ebb791d151eb04ba9924024f7959deca5326ccb9d173ff8cc0e6a19f  dscan/bin/c-vector

`shape-ctl` contains the proved shape words, linked by the lane's harness
build. `c-vector` is arm (c)'s emitted C with the same three scans patched
in ([ATTRIBUTION.md](../../arm-b/experiments/ATTRIBUTION.md)). It is
unproved.

[observed] **Checks before timing.** `same-spans.mjs` on Studio A, all nine
arms, `dev-accepted.cat` and `heldout-accepted.cat`: 2 files, 9 arms,
0 differing files, 0 execution failures.

[observed] **Studio A was not quiet.** The script waited 30 minutes for
the one-minute load to fall below 2.5. It did not, so the run started at
18:23:17Z at a load of 3.66 and ended at 18:24:20Z at 4.46. Commands, in
`~/laser-bench/lexer` (`dscan.sh`), followed the same pattern as the
shape-vs-b record: nine interleaved rounds, 50 iterations and 5 warmups,
forward order and then reversed, on dev and then held-out. All 324/324
runs consumed the whole input with 0 refusals. Raw rows:
[2026-10-30-studio-a-dscan.jsonl](2026-10-30-studio-a-dscan.jsonl) (field
`session`; tell the arms apart by `binary`).

[observed] Each cell gives the median of nine round medians in ms, then
the ratio to the same session's arm (c):

| Arm | dev 1 | dev 2 (rev.) | held-out 1 | held-out 2 (rev.) |
|---|---:|---:|---:|---:|
| b (hand-written NEON Rust) | 1.744 · 0.539 | 1.734 · 0.531 | 1.194 · 0.512 | 1.192 · 0.512 |
| c-vector (unproved C + scans) | 2.245 · 0.694 | 2.230 · 0.682 | 1.601 · 0.686 | 1.581 · 0.679 |
| c-O3 (arm (c)) | 3.237 · 1.000 | 3.269 · 1.000 | 2.332 · 1.000 | 2.330 · 1.000 |
| **dscan-all (unproved)** | **3.239 · 1.001** | **3.236 · 0.990** | **2.308 · 0.990** | **2.296 · 0.986** |
| dscan-ident | 3.907 · 1.207 | 3.952 · 1.209 | 2.844 · 1.220 | 2.832 · 1.216 |
| dscan-line | 4.207 · 1.300 | 4.134 · 1.265 | 2.958 · 1.269 | 2.974 · 1.277 |
| dscan-quote | 4.444 · 1.373 | 4.366 · 1.336 | 3.109 · 1.333 | 3.110 · 1.335 |
| shape-ctl (proved words) | 4.517 · 1.396 | 4.560 · 1.395 | 3.276 · 1.405 | 3.306 · 1.419 |
| shaped (proved, recorded binary) | 4.686 · 1.448 | 4.556 · 1.394 | 3.190 · 1.368 | 3.323 · 1.427 |

[inferred] Readings:

- **`dscan-all` ties or slightly beats arm (c):** 0.986–1.001× in all
  four sessions, and 1.86–1.93× arm (b). It takes 0.70–0.72× the time of
  `shape-ctl`, the proved words linked by the same harness.
- **What that would mean if proved.** LLP 0002.003 §11.2's first registered
  lexer minimum is "no slower than arm (c) at `-O3`". No proved image meets
  it yet: `shaped` runs at 1.37–1.45× here. A proof of these exact words
  would meet it with essentially zero margin. DSCAN.md prices that proof at
  12–30 lane-hours.
- **The noise is wider than in quiet records.** `shaped` reads 1.37–1.45×
  arm (c) here, against 1.37–1.41× on 2026-10-29. That spread is as large
  as `dscan-all`'s margin, so a claim of "faster than arm (c)" needs a quiet
  re-run of a proved image.
- **Each scan's saving, measured from `shape-ctl` in units of arm (c):**
  identifiers 0.19–0.20, the newline search 0.10–0.14, quoted contents
  0.02–0.08.
- **The remaining gap to arm (b) lies outside the scans.** The C control
  with the same scans runs at 0.68–0.69× arm (c), so the proved image's
  scalar walker is still about 1.45× the C walker. DSCAN.md's profile
  places about 81% of the remaining samples outside the scan bodies.
