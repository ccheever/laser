# Parity record: unproved cumulative stack (Studio A, 2026-10-27)

**Status:** Recorded measurement of **unproved** images; no receipts
**Author:** orchestrating agent (Claude Opus 5.5)
**Date:** 2026-10-27 UTC

[observed] This records the official timing of the parity experiment in
[PARITY.md](../../arm-d/experiments/PARITY.md). The thirteen `parity/bin/*`
binaries are the lane's `raw/parity/bins/` products, copied to Studio A with
scp. Their SHA-256 matched the lane's `SHA256SUMS` (13/13) on Studio A before
timing. `bin/c-O3` (recorded arm (c)) and `bin/d-s4v2` (the fastest proved
image) are the same binaries as rec4 and rec5. Nothing in this record is
proved. Unproved images never receive receipts ([SEARCH.md](../../../SEARCH.md)).

[observed] Before timing, the orchestrator ran `same-spans.mjs` on Studio B
over `arm-c`, `loop-global`, `loop-cache`, `global-cache`, `scheduled` and
`immediates`. The results were 0 differing files and 0 execution failures:

- 310 dev files;
- **310 held-out files**;
- `dev-accepted.cat`, `dev.cat`, `heldout-accepted.cat` and `heldout.cat`.

On Studio A, all 15 timed arms were span-equal on both accepted
concatenations (`parity/spans.txt`). The held-out split was used only for
checking and for the third timing session. Nothing was tuned on it.

Machine: Apple M5 Ultra, 256 GiB, macOS 27.0.1, node v24.21.0; lima VM
stopped. Start and end, with load:

    2026-10-27T06:56:48Z
    23:56  up 4 days,  9:16, 1 user, load averages: 1.23 1.21 1.26
    2026-10-27T06:58:16Z
    23:58  up 4 days,  9:17, 1 user, load averages: 1.16 1.21 1.25

SHA-256 of runner, binaries and inputs on Studio A:

    62fba215664d7267ba5983aa97faee2b44ee5641735dc95da5255b16d26c0042  run.mjs
    9a9bb17c56a4b900ea3b860fb91e6cd4c5b796d7b8930459ceb5b51193c395a6  parity/bin/arm-c
    35247bb1832e228e76a85e9ac427c9508d5ff211ba596962cf123b1715de79c4  parity/bin/base
    7e47d52bcb5ff4f0bc1b7d46e8398a465e8a62e78724dc6cca323a2488a27fb1  parity/bin/routing
    1688b5b3332491e08ccd82c450d5a832f8393880bb5ef0046f4d337fd21847c1  parity/bin/newline
    85985792a3936c13d6b79b331a18f5c440bce4d1db30bc46539419f510ac2ff7  parity/bin/addresses
    a4454d905c6d5b9abc06d22d86a7627c68e2283fc1e7ca56f1de143798974827  parity/bin/state
    aa89e673b8753058ee866ac5b0526fed1896e3351927b3a8bf5888ad60c4d7c0  parity/bin/flags
    411adeef5551d7c2fb6994c4c1f95052c420599c4c881a0b01de14a07bc62800  parity/bin/immediates
    075acaa8cbcf6b43303743be4f3b1b2c1740ba27d4f3c249395c7556ac588b6d  parity/bin/loop-cache
    be50fc336d9f0e1aeb5551ff8d7781e5ad22e31483c3e5079ec943690c7d000f  parity/bin/global
    8db33bac97a8a9e75455a63a114c2982ec201c5edb9edb89d28651b08887a396  parity/bin/global-cache
    9765d12f9504faaf81d23fea534ed1da8215250169f46e0c11163c1fdbf6734f  parity/bin/loop-global
    db0bbc6c6f47ab743680975aa735a97d18dda18e4df18aac598cc388dba4e466  parity/bin/scheduled
    e236a59f2a5bc404a1e6960bb4fce37d5f2a34b99419f53c2efd4dce1344753d  bin/c-O3
    7a310b977e4dfd05518b19a366989f54c3f3d8f67b4e8da18b7b81be185c5753  bin/d-s4v2
    eb0a89da0b4ae5c1847d8e9d2260e8cacfdbb8f00dab2a3fd031b54e087d470b  inputs/dev-accepted.cat
    52e1f1ad3e671f3bc1e50a6eab5882ab43dde7f56d48943dc5537c2d826d24b2  inputs/heldout-accepted.cat

Commands, in `~/laser-bench/lexer`. `$F` lists the 15 arms in the table's
order, and `$R` lists them reversed:

    node run.mjs $F --input inputs/dev-accepted.cat --rounds 9 --iters 50 --warmup 5 --out parity/dev-1.jsonl
    node run.mjs $R --input inputs/dev-accepted.cat --rounds 9 --iters 50 --warmup 5 --out parity/dev-2.jsonl
    node run.mjs $F --input inputs/heldout-accepted.cat --rounds 9 --iters 50 --warmup 5 --out parity/heldout-1.jsonl

[observed] All 405/405 runs exited 0. Each consumed the whole input with
0 refusals. Cells give the median of nine round medians in ms, then
[min–max], then the ratio to the same session's `arm-c` (the GAP harness
build of arm (c)). Raw rows:
[2026-10-27-studio-a-parity.jsonl](2026-10-27-studio-a-parity.jsonl)
(field `session`).

| Arm | dev, session 1 | × c | dev, session 2 (reversed) | × c | held-out | × c |
|---|---:|---:|---:|---:|---:|---:|
| arm-c (GAP harness) | 2.691 [2.681–2.746] | 1.000 | 2.692 [2.673–2.711] | 1.000 | 1.923 [1.908–2.006] | 1.000 |
| c-O3 (recorded arm (c)) | 2.698 [2.677–2.722] | 1.003 | 2.691 [2.686–2.713] | 0.999 | 1.930 [1.913–1.979] | 1.004 |
| base (all-postopt) | 4.801 [4.782–4.829] | 1.784 | 4.796 [4.770–4.824] | 1.781 | 3.444 [3.416–3.462] | 1.791 |
| routing | 4.240 [4.229–4.343] | 1.576 | 4.249 [4.230–4.288] | 1.578 | 3.036 [3.027–3.048] | 1.579 |
| newline | 3.921 [3.911–3.970] | 1.457 | 3.937 [3.912–3.970] | 1.462 | 2.803 [2.792–2.819] | 1.458 |
| addresses | 3.806 [3.779–3.960] | 1.415 | 3.814 [3.783–3.913] | 1.417 | 2.725 [2.708–2.728] | 1.417 |
| state | 3.705 [3.687–3.729] | 1.377 | 3.694 [3.678–3.708] | 1.372 | 2.642 [2.626–2.653] | 1.374 |
| flags | 3.512 [3.492–3.562] | 1.305 | 3.520 [3.489–3.555] | 1.307 | 2.519 [2.503–2.528] | 1.310 |
| immediates | 3.504 [3.492–3.532] | 1.302 | 3.515 [3.508–3.523] | 1.306 | 2.510 [2.497–2.522] | 1.305 |
| loop-cache | 3.485 [3.469–3.525] | 1.295 | 3.492 [3.463–3.522] | 1.297 | 2.499 [2.480–2.510] | 1.299 |
| global (from immediates) | 3.535 [3.527–3.574] | 1.314 | 3.532 [3.518–3.550] | 1.312 | 2.523 [2.503–2.615] | 1.312 |
| global-cache | 3.492 [3.487–3.532] | 1.298 | 3.508 [3.471–3.566] | 1.303 | 2.502 [2.490–2.585] | 1.301 |
| loop-global (from loop-cache) | 3.468 [3.442–3.492] | 1.289 | 3.473 [3.445–3.484] | 1.290 | 2.481 [2.466–2.505] | 1.290 |
| scheduled | 3.465 [3.445–3.499] | 1.288 | 3.472 [3.449–3.497] | 1.289 | 2.476 [2.469–2.492] | 1.288 |
| d-s4v2 (proved V2) | 7.589 [7.567–7.612] | 2.821 | 7.584 [7.574–7.599] | 2.817 | 5.462 [5.451–5.481] | 2.840 |

[observed] The GAP-harness clang control matches recorded arm (c) within
0.4% in all three sessions. The two dev sessions agree within 0.6% on every
row. The held-out ratios match the dev ratios within 0.01×.

[inferred] Four readings, all for unproved images:

- **Studio B was close.** Its numbers ranked the steps in the same order.
  The 1.25× it gave for its second session was noise. The quiet-machine
  result is **1.29×**.
- **No global allocator is needed.** The cumulative stack reaches 1.295–1.299×
  without the global allocator (`loop-cache`). Adding it buys about
  0.5–1 point.
- **Scheduling buys nothing.** It is within noise.
- **What remains.** From the proved V2 image at 2.82×, a verified version of
  this stack would remove about 84% of the gap to clang. It would not remove
  the last 29%.
- **This is not V2's shape.** The stack builds on `all-postopt`, which
  carries SHAPE's extra identifier tables and unproved inlining and
  promotion. PARITY.md proposes retuning the same fixes on the table-free V2
  shape first, before any proof campaign.
