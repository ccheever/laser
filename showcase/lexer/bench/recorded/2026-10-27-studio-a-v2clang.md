# V2-through-clang record (Studio A, 2026-10-27)

**Status:** Recorded measurement of **unproved** images; no receipts
**Author:** orchestrating agent (Claude Opus 5.5)
**Date:** 2026-10-27 UTC

[observed] This is the official timing for
[V2CLANG.md](../../arm-d/experiments/V2CLANG.md). The six `v2clang/bin/*`
binaries are the lane's `raw/v2clang/bins/` products, copied to Studio A
with scp. Their SHA-256 values match the lane's built binaries on Studio B (6/6).
`bin/c-O3` (recorded arm (c)), `bin/d-s4v2` (proved V2) and `bin/b`
(recorded arm (b)) are the binaries used in rec4 and rec5. Only `d-s4v2` is
proved. Unproved images never receive receipts
([SEARCH.md](../../../SEARCH.md)).

[observed] Before timing, the orchestrator ran `same-spans.mjs` on Studio B
over `arm-c`, `control`, `v2`, `v2-inline`, `v2-core` and `frozen-laser`. On
each of the following there were 0 differing files and 0 execution failures:

- 310 dev files;
- **310 held-out files**;
- `dev-accepted.cat`, `dev.cat`, `heldout-accepted.cat` and `heldout.cat`.

On Studio A, all nine timed arms were span-equal on both accepted
concatenations (`v2clang/spans.txt`). The held-out split was used only for
checking and for the third session. Nothing was tuned on it.

Machine: Apple M5 Ultra, 256 GiB, macOS 27.0.1, node v24.21.0; lima VM
stopped. Start and end, with load:

    2026-10-27T15:40:01Z
    8:40  up 4 days, 17:59, 1 user, load averages: 1.24 1.23 1.17
    2026-10-27T15:40:51Z
    8:40  up 4 days, 18 hrs, 1 user, load averages: 1.33 1.26 1.18

SHA-256 of the new binaries on Studio A (recorded `bin/*` hashes are in rec4
and rec5):

    a71fc874cae656b4db9c4bd3a08e0227987927135c6347b574fb891700223a15  v2clang/bin/arm-c
    71bd5c85b890e8537b2733884af83eb1b8dc6738aef5f44ee86185f4a7715b8c  v2clang/bin/control
    1a5998632588ad25ee90b8ea85b6d165b65093a8714f6a2702f7077ddcd7213a  v2clang/bin/frozen-laser
    938146122b431b95036b007488b36b8e3862dd7d1ccd21787992c2ebca153d14  v2clang/bin/v2
    c71c3481446c78f7463a9ad119608cca602ac00e732b4928ecde17872dc7dfed  v2clang/bin/v2-core
    34d4a532b7fac0ebed971437f3921af85d55c4143ee10a3847e115e2f4c8e438  v2clang/bin/v2-inline
    7a310b977e4dfd05518b19a366989f54c3f3d8f67b4e8da18b7b81be185c5753  bin/d-s4v2

Commands, in `~/laser-bench/lexer`. `$F` lists the nine arms in the table's
order, and `$R` lists them reversed:

    node run.mjs $F --input inputs/dev-accepted.cat --rounds 9 --iters 50 --warmup 5 --out v2clang/dev-1.jsonl
    node run.mjs $R --input inputs/dev-accepted.cat --rounds 9 --iters 50 --warmup 5 --out v2clang/dev-2.jsonl
    node run.mjs $F --input inputs/heldout-accepted.cat --rounds 9 --iters 50 --warmup 5 --out v2clang/heldout-1.jsonl

[observed] All 243/243 runs exited 0. Each consumed the whole input with
0 refusals. Each cell gives the median of nine round medians in ms, then
[min–max], then the ratio to the same session's `c-O3` (recorded arm (c)).
Raw rows:
[2026-10-27-studio-a-v2clang.jsonl](2026-10-27-studio-a-v2clang.jsonl)
(field `session`).

| Arm | dev, session 1 | × c | dev, session 2 (reversed) | × c | held-out | × c |
|---|---:|---:|---:|---:|---:|---:|
| arm-c (GAP harness) | 2.713 [2.680–2.810] | 1.000 | 2.707 [2.674–2.813] | 0.998 | 1.923 [1.915–1.948] | 0.994 |
| c-O3 (recorded arm (c)) | 2.713 [2.681–2.786] | 1.000 | 2.712 [2.668–2.776] | 1.000 | 1.935 [1.922–2.007] | 1.000 |
| control (frozen IR → C → clang) | 2.804 [2.788–2.818] | 1.033 | 2.807 [2.793–2.819] | 1.035 | 2.014 [2.001–2.023] | 1.041 |
| frozen-laser (diagnostic) | 3.009 [2.998–3.087] | 1.109 | 3.034 [3.008–3.086] | 1.119 | 2.160 [2.150–2.181] | 1.117 |
| **v2 (V2's IR → C → clang)** | **2.641 [2.633–2.653]** | **0.974** | **2.665 [2.630–2.679]** | **0.982** | **1.910 [1.888–1.931]** | **0.987** |
| v2-inline (inlined V2 → C → clang) | 2.480 [2.470–2.500] | 0.914 | 2.494 [2.472–2.534] | 0.920 | 1.782 [1.757–1.789] | 0.921 |
| v2-core (V2 words, GAP wrapper) | 7.584 [7.567–7.753] | 2.795 | 7.578 [7.564–7.726] | 2.794 | 5.452 [5.441–5.470] | 2.818 |
| **d-s4v2 (proved V2)** | **7.584 [7.569–7.604]** | **2.795** | **7.590 [7.557–7.630]** | **2.799** | **5.457 [5.451–5.525]** | **2.821** |
| b (recorded arm (b)) | 1.435 [1.383–1.459] | 0.529 | 1.449 [1.427–1.459] | 0.534 | 1.024 [1.000–1.042] | 0.529 |

[observed] The route control is **3.3–4.1% slower than arm (c)** on Studio A,
against 4.4–4.6% on Studio B. That is close to, but still above, the brief's
3% tolerance. The GAP-harness clang build matches recorded arm (c) within
0.6%. The two dev sessions agree within 0.9% on every row.

[inferred] Readings, all for unproved images except `d-s4v2`:

- **The gap is our compiler.** Proved V2 takes **2.85–2.87×** the time of
  the same V2 program compiled by clang.
- **The shape is worth about 6%.** Within the same route, V2 is 5.1–5.8%
  faster than the frozen control.
- **Arm (c) is a fair bar for V2's shape.** Clang on V2's shape lands at
  0.97–0.99× arm (c). The route's own cost (≈1.035×) roughly cancels the
  shape's gain, so the like-for-like bar for a reshaped image is within a
  few percent of arm (c).
- **Inlining helps clang too.** The inlined V2 shape under clang is
  0.91–0.92× arm (c), 6% faster than V2 under clang.
