# V2 promotion and inlining record (Studio A, 2026-10-27)

**Status:** Recorded measurement of **unproved** images; no receipts
**Author:** orchestrating agent (Claude Opus 5.5)
**Date:** 2026-10-27 UTC

[observed] This records the official timing of
[V2PROMO.md](../../arm-d/experiments/V2PROMO.md). The thirteen
`v2promo/bin/*` binaries are the lane's `raw/v2promo/bins/` products, the
list in its `binaries.json`. They were copied to Studio A with scp, and their
SHA-256 on Studio A matched Studio B. `bin/c-O3` and `bin/d-s4v2` are the
recorded arm (c) and proved V2 binaries. Nothing here is proved.

[observed] Before timing, the orchestrator ran `same-spans.mjs` on Studio B
over `arm-c`, `final-state`, `combined-state`, `call-homes`,
`parity-ranges`, `promote` and `inline`. It found 0 differing files and 0
execution failures on 310 held-out files and on `heldout.cat`, `dev.cat` and
`heldout-accepted.cat`. The lane had already checked the 310 dev files, the
dev concatenation and the 32 goldens. On Studio A, all 15 timed arms were
span-equal on both accepted concatenations. Held-out was used only for
checking and the third session.

Machine: Apple M5 Ultra, 256 GiB, macOS 27.0.1, node v24.21.0; lima VM
stopped. Start and end, with load:

    2026-10-27T08:29:36Z
    1:29  up 4 days, 10:48, 1 user, load averages: 1.37 1.51 1.47
    2026-10-27T08:31:24Z
    1:31  up 4 days, 10:50, 1 user, load averages: 1.72 1.63 1.52

SHA-256 on Studio A (`run.mjs` and inputs as in the
[parity record](2026-10-27-studio-a-parity.md)):

    9a9bb17c56a4b900ea3b860fb91e6cd4c5b796d7b8930459ceb5b51193c395a6  v2promo/bin/arm-c
    719bd81b3c9af4a588c915adce8742712220474902026ce971977c805ef26392  v2promo/bin/call-homes
    4f14d6d519f900f9fc63f4aaf19739988db282db700911df8717d490bb14ec9c  v2promo/bin/cleanup
    f9e13be45deb87d45fa8fee00f9bdf55f36e8e67fff8f356673c5e1ad8ca623b  v2promo/bin/combined
    96d6ef177dd7d99b7453a1d6e7b7226c7d9f87a838fff6355061317abdcab668  v2promo/bin/combined-state
    d6551022a15dc0ea30847836a80498716baa71964734f77ce470a933057ea2ab  v2promo/bin/final-state
    fac7a4b477136d0e0f7ca88c18faa68b2e4d676cbfd431be525fa14223192482  v2promo/bin/inline
    d63f86b980dcfbd996894072d83e7c7e7c29db75f31033eac5ffde08efe16170  v2promo/bin/inline-trimmed
    ae4cacd3c594ba02a341fef3173682659c554f3be5e16fa7e5dbe314843d168d  v2promo/bin/loop-cache
    075acaa8cbcf6b43303743be4f3b1b2c1740ba27d4f3c249395c7556ac588b6d  v2promo/bin/parity-loop-cache
    6ae69307e99aa60585fac7fd3449afd8295f1d2620b1e356fa34d2039008a2ba  v2promo/bin/parity-ranges
    5cb934f49db23aa53db60c10a76ef31197edcc79dbb8506d0775d5fb60752a0f  v2promo/bin/promote
    99480eaa3fc0a0f2e5564a7f513ab3c4d4d43f42b9a8c38a5252a90db8c37d03  v2promo/bin/v2
    e236a59f2a5bc404a1e6960bb4fce37d5f2a34b99419f53c2efd4dce1344753d  bin/c-O3
    7a310b977e4dfd05518b19a366989f54c3f3d8f67b4e8da18b7b81be185c5753  bin/d-s4v2

Commands, in `~/laser-bench/lexer`, with `$F` the 15 arms in the table's
order and `$R` reversed:

    node run.mjs $F --input inputs/dev-accepted.cat --rounds 9 --iters 50 --warmup 5 --out v2promo/dev-1.jsonl
    node run.mjs $R --input inputs/dev-accepted.cat --rounds 9 --iters 50 --warmup 5 --out v2promo/dev-2.jsonl
    node run.mjs $F --input inputs/heldout-accepted.cat --rounds 9 --iters 50 --warmup 5 --out v2promo/heldout-1.jsonl

[observed] All 405/405 runs exited 0, each consuming the whole input with 0
refusals. Cells give the median of nine round medians in ms, [min–max],
× the session's `arm-c`, and × `v2`. Raw rows are in
[2026-10-27-studio-a-v2promo.jsonl](2026-10-27-studio-a-v2promo.jsonl)
(field `session`).

| Arm | dev 1 ms | × c | × V2 | dev 2 ms | × c | × V2 | held-out ms | × c | × V2 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| arm-c (GAP harness) | 2.689 [2.679–2.727] | 1.000 | 0.355 | 2.691 [2.673–2.733] | 1.000 | 0.355 | 1.922 [1.910–1.997] | 1.000 | 0.352 |
| c-O3 (recorded arm (c)) | 2.696 [2.685–2.719] | 1.002 | 0.356 | 2.695 [2.680–2.751] | 1.002 | 0.356 | 1.927 [1.915–1.957] | 1.003 | 0.353 |
| d-s4v2 (proved V2, recorded) | 7.584 [7.565–7.627] | 2.820 | 1.001 | 7.590 [7.566–7.615] | 2.820 | 1.001 | 5.460 [5.449–5.472] | 2.840 | 1.001 |
| v2 (rebuilt from pinned words) | 7.578 [7.558–7.588] | 2.818 | 1.000 | 7.582 [7.555–7.595] | 2.817 | 1.000 | 5.455 [5.444–5.466] | 2.838 | 1.000 |
| V2RETUNE loop-cache (start) | 5.706 [5.700–5.718] | 2.122 | 0.753 | 5.715 [5.704–5.837] | 2.124 | 0.754 | 4.106 [4.099–4.120] | 2.136 | 0.753 |
| cleanup | 5.356 [5.334–5.381] | 1.992 | 0.707 | 5.351 [5.343–5.394] | 1.988 | 0.706 | 3.842 [3.831–3.868] | 1.999 | 0.704 |
| promote | 4.991 [4.967–5.023] | 1.856 | 0.659 | 4.986 [4.966–5.014] | 1.853 | 0.658 | 3.562 [3.542–3.571] | 1.853 | 0.653 |
| inline | 4.966 [4.955–4.993] | 1.846 | 0.655 | 4.968 [4.956–5.030] | 1.846 | 0.655 | 3.565 [3.549–3.592] | 1.855 | 0.654 |
| inline-trimmed | 4.982 [4.968–5.113] | 1.852 | 0.657 | 4.977 [4.959–4.995] | 1.850 | 0.656 | 3.576 [3.558–3.582] | 1.861 | 0.656 |
| combined | 4.679 [4.655–4.707] | 1.740 | 0.617 | 4.671 [4.651–4.700] | 1.736 | 0.616 | 3.341 [3.332–3.360] | 1.738 | 0.612 |
| combined-state | 4.588 [4.568–4.623] | 1.706 | 0.606 | 4.593 [4.581–4.750] | 1.707 | 0.606 | 3.279 [3.267–3.297] | 1.706 | 0.601 |
| call-homes | 4.372 [4.346–4.391] | 1.626 | 0.577 | 4.369 [4.355–4.393] | 1.624 | 0.576 | 3.134 [3.111–3.150] | 1.630 | 0.574 |
| final-state | 4.307 [4.294–4.517] | 1.602 | 0.568 | 4.332 [4.311–4.334] | 1.610 | 0.571 | 3.083 [3.067–3.172] | 1.604 | 0.565 |
| PARITY loop-cache (control) | 3.496 [3.467–3.526] | 1.300 | 0.461 | 3.497 [3.471–3.506] | 1.299 | 0.461 | 2.501 [2.489–2.507] | 1.301 | 0.458 |
| PARITY, tables replaced by range tests (control) | 3.682 [3.666–3.693] | 1.369 | 0.486 | 3.681 [3.667–3.711] | 1.368 | 0.485 | 2.629 [2.620–2.637] | 1.368 | 0.482 |

[observed] Two consistency checks:

- `v2` and the recorded proved `d-s4v2` agree within 0.1%.
- The V2RETUNE start and PARITY controls reproduce their records within
  0.01× (2.122–2.136× and 1.299–1.301×).

[inferred] Three readings, all for unproved images:

- **The V2 route reaches 1.602–1.610× arm (c).** That is promotion,
  inlining, caller-home reuse and the recipes, applied to the canonical V2
  words with no tables (`final-state`).
- **The tables cost little.** PARITY's prototype with its tables replaced
  by range tests (`parity-ranges`) runs at 1.368–1.369×, against 1.299–1.301×
  with tables. Tables explain about 0.07 of PARITY's lead. The remaining
  ~0.23–0.24 points between the two table-free images come from PARITY's
  shape and allocation, which V2's route does not reproduce.
