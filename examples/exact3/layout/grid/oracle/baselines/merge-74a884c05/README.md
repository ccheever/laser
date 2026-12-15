# Rust comparisons after the merge of 74a884c05

Measured on macOS arm64 with rustc 1.100.1, Exact3 fa6a2bcc and
Laser 9d7587d8. The [summary](summary.json) records the host and full
pins. The Rust source is the optimized shipping solver. The integrated
arms use the same layout API, release optimization, abort on panic and
ThinLTO. The K arm includes the generated bindings and Rust carrier.
Only the isolated geometry build disables Cargo LTO on both sides.

## Measurements

The [420 pairs](pairs.csv) cover 28 workloads with 15 alternating
pairs each. Every pair includes a second Rust sample. The two named
and ten joined comparisons used 51e9d9f94. The sixteen isolated
comparisons used abbec50ed. Those groups do not use the named-line
base helpers. [Another 180 pairs](before-refresh.csv) record the
two named and ten joined comparisons on abbec50ed before the base
refresh. Their checksums and iteration counts match the repeat on
51e9d9f94. The selected K is byte-identical. Differences in elapsed
time do not measure a change to the solver.

Each row gives the median change in elapsed time relative to Rust.
The interval uses ranks 4 and 12 of the 15 paired percentage changes.
The control column uses the second Rust sample instead of K. The last
two columns give median peak resident bytes across three additional
process runs per arm. The summary contains all six peak readings.
The measurements share a host with other work. Wide intervals and
large control shifts limit precision, especially on shorter calls.

| Workload | K median | Ranks 4 and 12 | Control median | Rust RSS in bytes | K RSS in bytes |
|---|---:|---:|---:|---:|---:|
| repeat-template | -28.46% | -31.83 to -22.08% | -9.17% | 3,096,576 | 2,719,744 |
| block | +1.00% | -19.72 to +4.03% | +0.20% | 5,160,960 | 5,111,808 |
| alignment | +232.53% | +154.33 to +264.36% | -0.05% | 2,621,440 | 2,637,824 |
| solve | +216.49% | +198.56 to +221.01% | -5.62% | 3,948,544 | 4,030,464 |
| natural-item | +2770.26% | +2227.78 to +2946.29% | -0.92% | 2,867,200 | 2,949,120 |
| natural-walk | +2562.31% | +2400.54 to +2731.63% | -0.34% | 2,867,200 | 3,194,880 |
| placement | +71.55% | +67.86 to +92.63% | -0.57% | 3,063,808 | 2,998,272 |
| waterfall | +217.24% | +200.14 to +256.22% | -0.30% | 2,506,752 | 2,523,136 |
| columns | +163.04% | +111.93 to +187.99% | -0.07% | 2,506,752 | 2,523,136 |
| section-append | +8.04% | +7.38 to +8.86% | -0.94% | 5,668,864 | 5,668,864 |
| section-resize | +17.99% | +15.33 to +19.47% | +0.15% | 5,668,864 | 5,816,320 |
| section-sparse | +23.04% | +6.32 to +33.50% | -1.53% | 5,210,112 | 5,259,264 |
| section-dense | +12.71% | -2.61 to +39.73% | -1.62% | 5,423,104 | 5,455,872 |
| section-position | +15.13% | +13.50 to +16.32% | +0.52% | 3,801,088 | 3,833,856 |
| section-fixed | +26.87% | +6.58 to +31.31% | -2.26% | 5,341,184 | 5,341,184 |
| section-flex | +31.11% | +19.56 to +43.89% | -1.87% | 5,488,640 | 5,275,648 |
| section-flow | +15.90% | +15.35 to +16.93% | -0.23% | 3,866,624 | 3,850,240 |
| section-frame | +13.83% | +7.38 to +19.92% | -0.77% | 3,801,088 | 3,784,704 |
| joined-solve | +267.33% | +263.58 to +280.58% | -0.89% | 3,751,936 | 4,145,152 |
| lane-resume | +237.23% | +216.16 to +240.08% | -1.32% | 4,194,304 | 4,456,448 |
| lane-cold | +162.97% | +79.64 to +193.05% | -0.85% | 3,981,312 | 4,292,608 |
| joined-append | +254.72% | +213.58 to +291.58% | -1.07% | 5,832,704 | 6,258,688 |
| joined-resize | +200.07% | +193.33 to +225.14% | +1.24% | 5,799,936 | 6,307,840 |
| joined-sparse | +233.60% | +225.02 to +317.52% | -1.43% | 5,357,568 | 5,931,008 |
| joined-dense | +165.49% | +158.49 to +260.67% | +4.24% | 5,373,952 | 6,012,928 |
| joined-position | +202.97% | +195.23 to +207.43% | -0.77% | 3,801,088 | 4,096,000 |
| joined-fixed | +778.46% | +528.94 to +1082.40% | -1.79% | 5,292,032 | 5,767,168 |
| joined-flex | +905.84% | +774.79 to +1275.89% | -1.30% | 5,341,184 | 5,750,784 |

The final ten rows are the integrated workloads. All ten favor Rust
even at rank 4. The repeated template lookup improved in isolation.
The block edit interval crosses zero. Neither supports adoption.

## Provider comparisons

The other 22 pairs use the groups' own eleven-pair harnesses at
abbec50ed. Their ranges use ranks 3 and 9. The [track samples](summary.json)
check 8,256 preflight cases and 524,288 carry calls per sample. The
median time change was +106.54%, with a range of +78.46% to +123.47%.
The Rust control was +5.73% with a range of −6.77% to +20.65%. Both
median peak readings were 2,539,520 bytes.

[Axis sizing](sizing.csv) measured 2,000 one-credit jobs per sample.
The median time change was +29.15%, with a range of +21.20% to
+69.88%. The Rust control was +6.32%, with a range of +1.04% to
+89.27%. K always ran between the two Rust samples. This order and
the large control shift leave the size of the difference uncertain.
Both median peak readings were 3,751,936 bytes.

[Placement edge timings](edges.csv) are supplementary. They lack a
second Rust control and are excluded from the 442 pairs.

## Reproduction

Run the commands in the [grid instructions](../../../README.md) from
a disposable copy. Run the root bench and joined-bench, the individual
group benches including geometry walk-bench, and the separate tracks
and sizing benches. The geometry, placement and sizing runners keep
their results under the Cargo target. Check pairs against the raw
files before drawing a timing conclusion.
