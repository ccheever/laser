# Block layout on proved dscan: Studio A

**Date:** 2026-11-01, 15:15:01–15:15:31 UTC
**Machine:** Studio A (Apple M5 Ultra, macOS 27.0.1)
**Report:** [LAYOUT3.md](../../arm-d/experiments/LAYOUT3.md). The laid-out image is **unproved**.

[observed] **Start rule.** The rule was fixed before the run: start only
when the five-minute load is below 4, and abort if that does not happen
within 8 hours. The run started after 4 checks, at a five-minute load
of 3.96. The largest process was `mediaanalysisd`, at about 180% CPU. The
one-minute load stayed between 3.54 and 3.73 in every session
(`start.txt`, `end.txt` and each record's `load_avg`).

[observed] **Binaries** (SHA-256 prefixes):

| Path | SHA-256 | What |
|---|---|---|
| `bin/b` | `41754b8f…` | arm (b) |
| `bin/c-O3` | `e236a59f…` | arm (c), Studio A's standing build |
| `dscan/bin/dscan-all` | `ce769a3d…` | proved dscan, the 2026-10-30 binary bound in §7.15 |
| `layout3/bin/c` | `6c4b5886…` | arm (c), the lane's build |
| `layout3/bin/dscan` | `07e72a74…` | proved dscan, the lane's build |
| `layout3/bin/dscan-layout` | `7bd20f31…` | **laid-out dscan, unproved** |

[observed] **Checks and method.**
- **Same output:** all six arms are span-equal on `dev-accepted.cat` and
  `heldout-accepted.cat`, with 0 differing files and 0 failures
  (`regstate/same-spans.mjs`).
- **Timing:** `run.mjs`, 9 interleaved rounds, 50 iterations, 5 warmups.
  Sessions 1 and 2 use opposite arm orders.

## Result

[observed] Medians of nine round medians, in ms, and the ratio to Studio
A's arm (c):

| Session | arm (b) | arm (c) | dscan (ce769a3d) | dscan (lane) | **dscan-layout** |
|---|---:|---:|---:|---:|---:|
| dev, order 1 | 1.439 (0.524) | 2.745 (1) | 2.727 (0.994) | 2.727 (0.994) | **2.237 (0.815)** |
| dev, order 2 | 1.447 (0.532) | 2.720 (1) | 2.745 (1.009) | 2.725 (1.002) | **2.256 (0.829)** |
| held-out, order 1 | 1.039 (0.536) | 1.939 (1) | 1.944 (1.002) | 1.960 (1.011) | **1.614 (0.832)** |
| held-out, order 2 | 1.022 (0.529) | 1.933 (1) | 1.929 (0.998) | 1.945 (1.006) | **1.594 (0.825)** |

[observed] Same-round ratios, as median [min–max]:

| Session | dscan-layout / dscan (lane) | dscan-layout / arm (c) |
|---|---|---|
| dev, order 1 | 0.820 [0.801–0.846] | 0.818 [0.794–0.855] |
| dev, order 2 | 0.826 [0.810–0.842] | 0.828 [0.801–0.863] |
| held-out, order 1 | 0.830 [0.791–0.839] | 0.825 [0.785–0.856] |
| held-out, order 2 | 0.822 [0.789–0.858] | 0.826 [0.807–0.854] |

[inferred] Block layout makes the proved dscan words about **17–18%
faster** on Studio A. The laid-out image runs at **0.815–0.832× arm (c)**.
That agrees with Studio B's 0.802–0.819×. Both dscan builds tie arm (c),
as §7.14 recorded. **No theorem covers the laid-out image.** These numbers
price what a proved layout layer would buy.

Raw records: `2026-11-01-studio-a-layout3-{dev,heldout}-{1,2}.jsonl`; start, end, hashes and span check: [env](2026-11-01-studio-a-layout3-env.txt); script: [run](2026-11-01-studio-a-layout3-run.sh).

## v2: the checker-compatible re-plan

[observed] The frozen layout-proof checker accepts undecodable filler only in
unchanged blocks. v1 inserted jumps after its two filler blocks, so lane
sc-layout-dscan2 re-planned the image to keep them unchanged
([LAYOUT3.md](../../arm-d/experiments/LAYOUT3.md), v2 section). v1 remains in
`image/dscan-layout-unproved/v1/`.

[observed] **The run.** It was timed at 15:53 UTC under the same start rule
(five-minute load 2.47), with one-minute load 2.25–2.59. All five arms are
span-equal on both accepted concatenations. The v2 binary is
`dscan-layout2`, SHA-256 `6ec55c74…`.

| Session | dscan (ce769a3d) | v1 | **v2** | same-round v2 / v1, median [min–max] |
|---|---:|---:|---:|---|
| dev, order 1 | 0.982 | 0.804 | **0.809** | 1.006 [0.968–1.055] |
| dev, order 2 | 1.024 | 0.826 | **0.823** | 0.996 [0.960–1.046] |
| held-out, order 1 | 1.025 | 0.840 | **0.830** | 0.989 [0.931–1.051] |
| held-out, order 2 | 1.016 | 0.834 | **0.835** | 1.006 [0.902–1.093] |

The image columns are ratios to Studio A's arm (c), `c-O3`.

[inferred] **v2 ties v1**, at 0.809–0.835× arm (c). v2 is the image the
layout proof targets.

Raw records: `2026-11-01-studio-a-layout3-v2-{dev,heldout}-{1,2}.jsonl` and
[env](2026-11-01-studio-a-layout3-v2-env.txt).
