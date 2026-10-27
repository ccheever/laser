# Registers record (Studio A, 2026-10-27)

**Status:** Recorded measurement of **unproved** images; no receipts
**Author:** orchestrating agent (Claude Opus 5.5)
**Date:** 2026-10-27 UTC

[observed] This is the official timing for
[REGSTATE.md](../../arm-d/experiments/REGSTATE.md). The 21 `regstate/bin/*`
binaries are the lane's `raw/regstate/bins/` products listed in its
`SHA256SUMS`, copied to Studio A with scp. Their SHA-256 values on Studio A
match Studio B (21/21). `bin/c-O3` (recorded arm (c)) and `bin/d-s4v2`
(proved V2) are the rec4/rec5 binaries. Only `d-s4v2` is proved. Unproved
images never receive receipts ([SEARCH.md](../../../SEARCH.md)).

[observed] Before timing, the orchestrator ran `same-spans.mjs` on Studio B
over all 21 binaries. On each of the following there were 0 differing files
and 0 execution failures:

- 310 dev files;
- **310 held-out files**;
- `dev-accepted.cat`, `dev.cat`, `heldout-accepted.cat` and `heldout.cat`.

On Studio A, all 23 timed arms were span-equal on both accepted
concatenations (`regstate/spans.txt`). The held-out split was used only for
checking and for the third session. Nothing was tuned on it.

Machine: Apple M5 Ultra, 256 GiB, macOS 27.0.1, node v24.21.0; lima VM
stopped. Start and end, with load:

    2026-10-27T15:47:57Z
    8:47  up 4 days, 18:07, 1 user, load averages: 1.35 1.40 1.26
    2026-10-27T15:50:02Z
    8:50  up 4 days, 18:09, 1 user, load averages: 1.49 1.45 1.30

SHA-256 of the new binaries on Studio A:

    9a9bb17c56a4b900ea3b860fb91e6cd4c5b796d7b8930459ceb5b51193c395a6  regstate/bin/arm-c
    9765d12f9504faaf81d23fea534ed1da8215250169f46e0c11163c1fdbf6734f  regstate/bin/loop-global
    6ae69307e99aa60585fac7fd3449afd8295f1d2620b1e356fa34d2039008a2ba  regstate/bin/parity-ranges
    b4fbee1e23e0a188be3961467dbe19e23387d016f432c5dd60cc4f83f232a0c9  regstate/bin/ranges-addresses
    41423d47e87fe1e7770e1133c4fb108d37a635a0c2ddcf2666f22bc1c74bbd0c  regstate/bin/ranges-buffers
    dc19e3728ffe0098a68d2dfc614362b9387da04473903374e594d1054a5ad07b  regstate/bin/ranges-casefold
    7774e1840960ef715be8b8eac6c3e2fdd5aa3ec47f70a3ea81806b616f5196c9  regstate/bin/ranges-chains
    5b63dcf8c3f7f7df7087af3988b2fd7dd800e5cffea5ca8989054948517e0128  regstate/bin/ranges-flex
    4853a7632ef3c4ca31f9ba3568088c04f8468cb97380ff951c42a80e06ac3de0  regstate/bin/ranges-locals
    47fd7a911e4dd56e31acb23c8c1ed1c3a5db2e4d5aa5e6806b9f8dfeca4ce585  regstate/bin/ranges-predicates
    2f2249459a503eb0dae2a35ef7f2be8853b0df6a50a9e3c48c1415aaf7b15017  regstate/bin/ranges-scavenge
    48ad87abd104e5ab1cefe4ca19e04f5d520b0706c7d6f5d3a61db39b1ca64b3e  regstate/bin/ranges-schedule
    d1a92d3a8f1ba2a757aba18b37c1be5d95644bc602f273e74369f94eb706b316  regstate/bin/ranges-state-fixed
    51ccdad64b4af413ce3c8b456a1bd5c463bc2eb8a4095f25f116315281941fb4  regstate/bin/tables-addresses
    e97b7e98fcab519778867aa22faa0f04a225b55de88520fc91bca85cbe5c5544  regstate/bin/tables-buffers
    49010e63fe5223fcfc9cc66684925042374f7e4a8e31b585b381ce2a4e573d17  regstate/bin/tables-chains
    82a4d94664ebce2fe5828b21204ada7189bcc6f3b3b24a39ab8adb47cc30ff42  regstate/bin/tables-flex
    e7a69e662a36a2dcde025932afd0f26e606a0bfa005b7e3d28c303087d1b79ee  regstate/bin/tables-locals
    330e7a970c4444dbb669e83c516ef9cd986cf4170dc2b2a6931716b795e029a1  regstate/bin/tables-scavenge
    1be514b6cbeb8b57ca45d80956d8c1ffe360f04a540ed7228bfb0ce51fcf0e3a  regstate/bin/tables-schedule
    a28f148a0bef0ddd35932656d5fc5a5d7f0b01b03591788446c30a00a8559c2c  regstate/bin/tables-state-fixed

Commands, in `~/laser-bench/lexer`. `$F` lists the 23 arms in the table's
order, and `$R` lists them reversed:

    node run.mjs $F --input inputs/dev-accepted.cat --rounds 9 --iters 50 --warmup 5 --out regstate/dev-1.jsonl
    node run.mjs $R --input inputs/dev-accepted.cat --rounds 9 --iters 50 --warmup 5 --out regstate/dev-2.jsonl
    node run.mjs $F --input inputs/heldout-accepted.cat --rounds 9 --iters 50 --warmup 5 --out regstate/heldout-1.jsonl

[observed] All 621/621 runs exited 0. Each consumed the whole input with
0 refusals. Each cell gives the median of nine round medians in ms, then
[min–max], then the ratio to the same session's `c-O3`. Raw rows:
[2026-10-27-studio-a-regstate.jsonl](2026-10-27-studio-a-regstate.jsonl)
(field `session`). Row names follow REGSTATE.md. The `tables-*` rows start
from `loop-global`, and the `ranges-*` rows from the table-free
`parity-ranges`. Each row is cumulative within its base.

| Arm | dev, session 1 | × c | dev, session 2 (reversed) | × c | held-out | × c |
|---|---:|---:|---:|---:|---:|---:|
| c-O3 (recorded arm (c)) | 2.696 [2.670–2.790] | 1.000 | 2.692 [2.675–2.756] | 1.000 | 1.933 [1.917–1.953] | 1.000 |
| d-s4v2 (proved V2) | 7.592 [7.570–7.615] | 2.816 | 7.597 [7.574–7.798] | 2.822 | 5.459 [5.455–5.483] | 2.824 |
| arm-c (GAP harness) | 2.688 [2.670–2.737] | 0.997 | 2.701 [2.687–2.717] | 1.004 | 1.930 [1.907–1.993] | 0.998 |
| loop-global (PARITY best, start) | 3.467 [3.450–3.507] | 1.286 | 3.474 [3.437–3.528] | 1.291 | 2.478 [2.464–2.497] | 1.282 |
| parity-ranges (table-free start) | 3.686 [3.664–3.803] | 1.367 | 3.684 [3.665–3.702] | 1.369 | 2.630 [2.622–2.640] | 1.360 |
| tables-state-fixed | 3.494 [3.429–3.548] | 1.296 | 3.512 [3.441–3.534] | 1.305 | 2.504 [2.441–2.523] | 1.295 |
| ranges-state-fixed | 3.640 [3.613–3.669] | 1.350 | 3.637 [3.618–3.656] | 1.351 | 2.599 [2.593–2.612] | 1.344 |
| tables-locals | 3.384 [3.359–3.410] | 1.255 | 3.384 [3.367–3.462] | 1.257 | 2.426 [2.410–2.482] | 1.255 |
| ranges-locals | 3.576 [3.567–3.614] | 1.326 | 3.594 [3.567–3.897] | 1.335 | 2.548 [2.532–2.740] | 1.318 |
| tables-buffers | 3.376 [3.356–3.422] | 1.252 | 3.368 [3.350–3.625] | 1.251 | 2.405 [2.390–2.428] | 1.244 |
| ranges-buffers | 3.588 [3.555–3.657] | 1.331 | 3.576 [3.561–3.609] | 1.328 | 2.550 [2.538–2.561] | 1.319 |
| tables-chains | 3.360 [3.344–3.389] | 1.246 | 3.367 [3.348–3.388] | 1.251 | 2.389 [2.380–2.418] | 1.236 |
| ranges-chains | 3.571 [3.555–3.600] | 1.324 | 3.579 [3.558–3.611] | 1.330 | 2.554 [2.530–2.573] | 1.321 |
| tables-flex | 3.270 [3.229–3.334] | 1.213 | 3.290 [3.255–3.295] | 1.222 | 2.337 [2.314–2.371] | 1.209 |
| ranges-flex | 3.528 [3.514–3.571] | 1.309 | 3.548 [3.521–3.561] | 1.318 | 2.513 [2.487–2.602] | 1.300 |
| **tables-scavenge** | **3.234 [3.211–3.307]** | **1.200** | **3.232 [3.201–3.298]** | **1.201** | **2.309 [2.281–2.333]** | **1.194** |
| ranges-scavenge | 3.473 [3.450–3.490] | 1.288 | 3.476 [3.446–3.524] | 1.291 | 2.473 [2.456–2.484] | 1.279 |
| tables-addresses | 3.260 [3.236–3.335] | 1.209 | 3.292 [3.238–3.302] | 1.223 | 2.334 [2.314–2.361] | 1.207 |
| ranges-addresses | 3.482 [3.455–3.502] | 1.292 | 3.481 [3.463–3.510] | 1.293 | 2.463 [2.449–2.490] | 1.274 |
| **ranges-predicates** | **3.324 [3.300–3.365]** | **1.233** | **3.319 [3.296–3.348]** | **1.233** | **2.360 [2.341–2.390]** | **1.221** |
| ranges-casefold | 3.413 [3.401–3.429] | 1.266 | 3.414 [3.391–3.445] | 1.268 | 2.423 [2.405–2.436] | 1.253 |
| tables-schedule | 3.261 [3.245–3.313] | 1.209 | 3.293 [3.235–3.325] | 1.223 | 2.323 [2.300–2.370] | 1.202 |
| ranges-schedule | 3.407 [3.388–3.433] | 1.264 | 3.427 [3.387–3.460] | 1.273 | 2.428 [2.415–2.448] | 1.256 |

[observed] The GAP-harness clang build matches recorded arm (c) within 0.4%.
The two starting rows reproduce the earlier parity and V2PROMO records:
`loop-global` at 1.282–1.291× and `parity-ranges` at 1.360–1.369×.

[inferred] Readings, all for unproved images:

- **A plateau near 1.2×.** The best row with identifier tables
  (`tables-scavenge`) is **1.194–1.201×** arm (c). The best table-free row
  (`ranges-predicates`) is **1.221–1.233×**. Neither reaches the brief's
  1.1× bar.
- **Registers bought about 0.09× with tables and 0.14× without**, over their
  starting images. REGSTATE.md reports that these images execute fewer core
  instructions and fewer private-frame accesses than clang. What remains is
  lower achieved IPC, which these counters cannot attribute to a cause.
