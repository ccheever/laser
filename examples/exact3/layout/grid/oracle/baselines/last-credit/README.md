# Returning on the last credit

The default implementation stays unchanged. In the trial, K sets
bit 8 in a successful action when the debit consumes the last credit.
The adapter performs the action and can return Continue at the end
of the loop if the balance is still zero. A child question, refusal
or published result still returns first. Existing early loop branches
take the original path. The replay checks both the action and the bit.

Use a disposable copy of this grid tree with the same
environment as the [root check](../../../README.md). Apply the
[patch](trial.patch) from the grid directory. The measurements use the
implementation in ecb7a86be. Keep an
unmodified copy for comparison.

```sh
patch -p1 < oracle/baselines/last-credit/trial.patch
./frame/check.sh
./check.sh handoffs
./frame/check.sh bench
./check.sh joined-bench
./check.sh profile
```

[Frame replay](frame.json) reproduced the same 6,266 input rows on
all targets and rejected 68 mutations, including inversion of the
last-credit flag. The [handoff record](handoffs.json) matched the
default byte for byte, including the ignored seed 1 failure on both
sides. All [1,024 lane comparisons](mixed.json) and each timed checksum
agreed. Each run pairs its own optimized Rust and K arms 15 times.
The two K versions were measured in separate runs. Ranges give ranks
4 and 12 of the paired changes. Positive means slower. RSS gives the
median of three separate peak process readings per arm in bytes.
The [binding counts](binding-calls.csv) use separate instrumented
binaries. The original counts are [here](../../binding-calls.csv).

| Workload | Default vs Rust | Trial vs Rust | Trial range | Rust control range | Rust RSS | Trial RSS | Default → trial entries |
|---|---|---|---|---|---|---|---|
| [section-flow](section-flow.csv) | [+16.35%](../../../frame/oracle/section-flow.csv) | +17.56% | +12.11 to +18.42% | -1.70 to +0.50% | 3,801,088 | 3,850,240 | Unmeasured |
| [section-frame](section-frame.csv) | [+12.45%](../../../frame/oracle/section-frame.csv) | +14.25% | +12.49 to +16.10% | -1.59 to +1.33% | 3,817,472 | 3,833,856 | Unmeasured |
| [joined-solve](joined-solve.csv) | [+68.77%](../../../oracle/joined-solve.csv) | +60.23% | +58.90 to +65.73% | -10.59 to +0.86% | 3,833,856 | 4,046,848 | 153,472 → 152,320 |
| [lane-resume](lane-resume.csv) | [+169.03%](../../../oracle/lane-resume.csv) | +166.99% | +149.69 to +194.19% | -4.57 to +8.72% | 4,063,232 | 4,227,072 | 327,168 → 286,208 |
| [lane-cold](lane-cold.csv) | [+30.12%](../../../oracle/lane-cold.csv) | +26.10% | +23.27 to +31.68% | -5.72 to +1.04% | 3,948,544 | 4,079,616 | 44,800 → 44,800 |
| [joined-append](joined-append.csv) | [+37.04%](../../../lane_updates/oracle/joined-append.csv) | +40.18% | +31.47 to +47.28% | -7.91 to -0.47% | 5,685,248 | 6,144,000 | 102,009 → 102,009 |
| [joined-resize](joined-resize.csv) | [+44.47%](../../../lane_updates/oracle/joined-resize.csv) | +45.56% | +44.19 to +53.81% | -7.99 to +14.39% | 5,701,632 | 6,078,464 | 130,750 → 130,750 |
| [joined-sparse](joined-sparse.csv) | [+49.57%](../../../patch/oracle/joined-sparse.csv) | +48.81% | +43.89 to +75.10% | -9.19 to +7.24% | 5,226,496 | 5,668,864 | 70,782 → 70,782 |
| [joined-dense](joined-dense.csv) | [+42.34%](../../../patch/oracle/joined-dense.csv) | +42.01% | +32.72 to +71.96% | -15.39 to +6.94% | 5,537,792 | 5,718,016 | 208,214 → 208,214 |
| [joined-position](joined-position.csv) | [+72.80%](../../../position/oracle/joined-position.csv) | +75.02% | +72.05 to +77.64% | -0.80 to +1.31% | 3,850,240 | 3,997,696 | 99,072 → 98,560 |
| [joined-fixed](joined-fixed.csv) | [+126.95%](../../../simple/oracle/joined-fixed.csv) | +114.16% | +91.63 to +147.84% | -16.65 to +1.50% | 4,964,352 | 5,341,184 | 273,936 → 273,936 |
| [joined-flex](joined-flex.csv) | [+120.05%](../../../simple/oracle/joined-flex.csv) | +115.41% | +101.12 to +128.05% | -10.89 to +14.12% | 5,210,112 | 5,439,488 | 301,696 → 301,696 |

The only changed entry count was gd_frame_charge. The one-credit
batch saved 40,960 calls over 128 solves. The ranges overlap for that
case and the remaining gap is large. The ordinary solve saved only
1,152 calls. Some workloads moved by several points without any change
in call count. The measurements do not establish a speedup for the
flag. It complicates the reply protocol, so it stays out of the solver.
