# Block layout on the priced route and on V2 (Studio A, 2026-10-27)

**Status:** Recorded measurement of **unproved** images; no receipts
**Author:** orchestrating agent (Claude Opus 5.5)
**Date:** 2026-10-27 UTC

[observed] This is the official timing for
[LAYOUT2.md](../../arm-d/experiments/LAYOUT2.md). The six `layout2/bin/*`
binaries are the lane's `raw/layout2/bins/` products listed in its
`SHA256SUMS`, copied to Studio A with scp. Their hashes on Studio A match
Studio B (6/6).

`regstate/bin/arm-c` is the GAP-harness clang build already timed in the
[registers record](2026-10-27-studio-a-regstate.md). `bin/c-O3` (recorded
arm (c)) and `bin/d-s4v2` (proved V2) are the rec4/rec5 binaries. The lane
built `v2-copy` from the deployed `d-s4v2` words. Its `d-s4v2` pin matches
Studio A's `bin/d-s4v2` hash, and the two time identically below.

Only `d-s4v2` is proved. Unproved images never receive receipts
([SEARCH.md](../../../SEARCH.md)).

[observed] **Checks before timing.** The orchestrator ran `same-spans.mjs`
on Studio B for `arm-c`, the three bases and the three layouts. Each of
the following showed 0 differing files and 0 execution failures:

- 310 dev files;
- **310 held-out files**;
- `dev-accepted.cat`, `dev.cat`, `heldout-accepted.cat` and `heldout.cat`.

On Studio A, all nine timed arms were span-equal on both accepted
concatenations (`layout2/spans.txt`).

[observed] **Layout only.** Set aside branches, labels and alignment
directives. The remaining instructions of each base and its layout form
identical multisets, and the data directives are identical:

| Base assembly | Layout assembly | Instructions |
|---|---|---:|
| `raw/regstate/gap-parity-ranges.s` | `raw/layout2/parity-ranges-trace-layout.s` | 3,400 |
| `raw/regstate/gap-loop-global.s` | `raw/layout2/loop-global-trace-layout.s` | 2,751 |
| `raw/layout2/v2-copy.s` | `raw/layout2/v2-copy-trace-layout.s` | 7,391 |

The layout profiles come from dev edge counts. The held-out split was used
only for checking and for the third session.

Machine: Apple M5 Ultra, 256 GiB, macOS 27.0.1, node v24.21.0; lima VM
stopped. Start and end, with load:

    2026-10-27T17:45:44Z
    10:45  up 4 days, 20:05, 1 user, load averages: 2.67 1.59 1.39
    2026-10-27T17:46:46Z
    10:46  up 4 days, 20:06, 1 user, load averages: 1.88 1.57 1.40

SHA-256 on Studio A:

    9765d12f9504faaf81d23fea534ed1da8215250169f46e0c11163c1fdbf6734f  layout2/bin/loop-global
    691ee48adad4ef27796b34f2a0da211595d9f63515ce77b6cf0891e04fff0f94  layout2/bin/loop-global-trace-layout
    6ae69307e99aa60585fac7fd3449afd8295f1d2620b1e356fa34d2039008a2ba  layout2/bin/parity-ranges
    b57090f607187a8c4f49f36e158cc741d7087a478d3e43e710d64b0d365feba5  layout2/bin/parity-ranges-trace-layout
    634fe26f02c9841a20531805409123cce6d42812b0a3b42c3587674c1fe00794  layout2/bin/v2-copy
    1d1c053e2848eb9a66e92555e6c78ec22d9c681774b86bb4d04ef5c161fc6b81  layout2/bin/v2-copy-trace-layout
    9a9bb17c56a4b900ea3b860fb91e6cd4c5b796d7b8930459ceb5b51193c395a6  regstate/bin/arm-c

Commands, in `~/laser-bench/lexer`. `$F` lists the nine arms in the
table's order, and `$R` lists them reversed:

    node run.mjs $F --input inputs/dev-accepted.cat --rounds 9 --iters 50 --warmup 5 --out layout2/dev-1.jsonl
    node run.mjs $R --input inputs/dev-accepted.cat --rounds 9 --iters 50 --warmup 5 --out layout2/dev-2.jsonl
    node run.mjs $F --input inputs/heldout-accepted.cat --rounds 9 --iters 50 --warmup 5 --out layout2/heldout-1.jsonl

[observed] All 243/243 runs exited 0. Each consumed the whole input with
0 refusals. Each cell gives the median of nine round medians in ms, then
[min–max], then the ratio to the same session's `c-O3`. Raw rows:
[2026-10-27-studio-a-layout2.jsonl](2026-10-27-studio-a-layout2.jsonl)
(field `session`).

| Arm | dev, session 1 | × c | dev, session 2 (reversed) | × c | held-out | × c |
|---|---:|---:|---:|---:|---:|---:|
| c-O3 (recorded arm (c)) | 2.712 [2.682–2.897] | 1.000 | 2.711 [2.686–2.729] | 1.000 | 1.930 [1.923–2.101] | 1.000 |
| d-s4v2 (proved V2) | 7.587 [7.571–7.627] | 2.797 | 7.587 [7.569–7.612] | 2.799 | 5.464 [5.447–5.483] | 2.832 |
| arm-c (GAP harness) | 2.689 [2.677–2.836] | 0.991 | 2.717 [2.677–2.802] | 1.002 | 1.915 [1.903–1.958] | 0.992 |
| parity-ranges (route (b) target, base) | 3.688 [3.670–3.781] | 1.360 | 3.686 [3.663–3.727] | 1.360 | 2.629 [2.622–2.645] | 1.362 |
| **parity-ranges-trace-layout** | **3.087 [3.074–3.090]** | **1.138** | **3.088 [3.075–3.110]** | **1.139** | **2.200 [2.196–2.213]** | **1.140** |
| loop-global (base) | 3.470 [3.441–3.508] | 1.279 | 3.478 [3.458–3.515] | 1.283 | 2.474 [2.463–2.487] | 1.282 |
| **loop-global-trace-layout** | **2.817 [2.812–2.827]** | **1.039** | **2.824 [2.808–2.848]** | **1.042** | **2.020 [2.018–2.037]** | **1.047** |
| v2-copy (ordinary copy of proved V2 words, base) | 7.586 [7.568–7.598] | 2.797 | 7.573 [7.556–7.593] | 2.794 | 5.459 [5.448–5.465] | 2.829 |
| **v2-copy-trace-layout** | **7.279 [7.276–7.295]** | **2.684** | **7.282 [7.279–7.294]** | **2.686** | **5.199 [5.196–5.331]** | **2.694** |

[observed] The GAP-harness clang build matches recorded arm (c) within 0.9%.
`parity-ranges` (1.360–1.362×) and `loop-global` (1.279–1.283×) reproduce
the earlier parity and registers records. `v2-copy` times within 0.2% of
`d-s4v2`.

[inferred] Readings, all for unproved images:

- **Layout carries over to route (b)'s target.** `parity-ranges` falls
  about 16%, from 1.36× to **1.138–1.140×** arm (c). `loop-global` falls
  about 19%, to **1.039–1.047×**. Held-out matches dev.
- **Layout barely helps V2:** about 4%, from 2.80× to 2.68–2.69×. V2's
  remaining cost is not branch layout.
