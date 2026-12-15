# Grid measurements after the placement audit

All ten integrated workloads favored optimized Rust. In the 16-child
solve the K overlay took 250.54% longer at the median. The placement
section took 65.07% longer. Keep shipping Rust.

This run used the grid sources from a clean archive of 5643e3ad4. The
[toolchain and measurements](summary.json) cover Laser 91ed8193,
Exact3 fa6a2bcc and rustc 1.100.1 on macOS arm64. The integrated
benchmark compiles the shipping Rust solver and the K overlay against
the same layout API with release optimization, abort on panic and
ThinLTO. The overlay includes the generated bindings and Rust job
carrier. Isolated geometry disables Cargo LTO on both sides. The
combined correctness checks ran concurrently with the timing run.

## Section and integrated timings

The [raw samples](pairs.csv) contain 15 pairs per workload. Rust and
K alternate which runs first. Every pair includes a second Rust time
as a control. Positive values mean longer elapsed time relative to
the first Rust sample in the pair. The interval reports ranks 4 and
12 of 15 paired changes. Peak resident memory is the median of three
separate process runs per arm. The final ten rows measure integration.

| Workload | K median | Ranks 4 and 12 | Control median | Rust RSS in bytes | K RSS in bytes |
|---|---:|---:|---:|---:|---:|
| repeat-template | -24.09% | -25.40 to -14.76% | -0.12% | 3,063,808 | 2,736,128 |
| block | +1.01% | -15.71 to +19.64% | +4.86% | 4,947,968 | 5,177,344 |
| alignment | +125.75% | +117.85 to +230.78% | +0.10% | 2,637,824 | 2,654,208 |
| solve | +225.88% | +215.72 to +243.90% | +0.22% | 3,883,008 | 3,997,696 |
| natural-item | +2207.07% | +2151.07 to +2620.56% | +0.00% | 2,867,200 | 2,949,120 |
| natural-walk | +2703.41% | +2469.54 to +4091.95% | -0.33% | 2,867,200 | 3,194,880 |
| placement | +65.07% | +17.74 to +75.91% | -1.50% | 3,031,040 | 2,998,272 |
| waterfall | +208.08% | +194.47 to +302.27% | -0.20% | 2,506,752 | 2,523,136 |
| columns | +183.77% | +148.94 to +393.42% | -0.37% | 2,490,368 | 2,506,752 |
| section-append | +9.51% | +8.80 to +59.22% | +0.20% | 5,685,248 | 5,570,560 |
| section-resize | +17.10% | +11.17 to +18.22% | +0.67% | 5,668,864 | 6,078,464 |
| section-sparse | +22.58% | +21.78 to +23.73% | -0.93% | 5,160,960 | 5,111,808 |
| section-dense | +14.50% | +10.11 to +24.31% | -0.43% | 5,586,944 | 5,406,720 |
| section-position | +13.51% | -7.04 to +31.93% | -0.77% | 3,817,472 | 3,817,472 |
| section-fixed | +41.03% | +0.44 to +87.83% | -10.21% | 5,160,960 | 5,390,336 |
| section-flex | +32.41% | -5.65 to +35.54% | +0.47% | 5,505,024 | 5,406,720 |
| section-flow | +14.56% | +13.50 to +16.13% | -0.81% | 3,899,392 | 3,833,856 |
| section-frame | +12.23% | -0.81 to +13.50% | +1.31% | 3,817,472 | 3,833,856 |
| joined-solve | +250.54% | +227.92 to +263.28% | -2.17% | 3,817,472 | 4,259,840 |
| lane-resume | +229.69% | +204.84 to +289.46% | -1.56% | 4,210,688 | 4,390,912 |
| lane-cold | +156.31% | +126.70 to +199.78% | -0.59% | 4,046,848 | 4,308,992 |
| joined-append | +276.44% | +251.42 to +340.25% | +2.26% | 6,160,384 | 5,996,544 |
| joined-resize | +210.11% | +176.55 to +241.36% | -5.56% | 5,734,400 | 6,619,136 |
| joined-sparse | +219.36% | +206.84 to +262.66% | +0.76% | 5,226,496 | 5,881,856 |
| joined-dense | +167.16% | +124.01 to +183.36% | -0.67% | 5,554,176 | 5,963,776 |
| joined-position | +207.56% | +172.22 to +251.87% | -1.05% | 3,850,240 | 4,194,304 |
| joined-fixed | +965.42% | +857.59 to +1011.36% | +0.18% | 5,259,264 | 5,881,856 |
| joined-flex | +933.34% | +866.42 to +1098.37% | +0.78% | 5,537,792 | 5,849,088 |

The sample order, iteration counts and checksums of all 420 pairs
match the [previous run](../compiler-91ed8193/pairs.csv). Rank 4 is
positive on every integrated workload. In the ordinary solve the
Rust control ranged from -9.92% to +1.44% at the same ranks. The
placement interval was +17.74% to +75.91%. The only code change to
the production join was deletion of an unreachable branch. A change
in timing across two shared-host runs cannot establish its cost.

## Track and sizing timings

The remaining 22 pairs use eleven samples per workload. Each entry
gives the median and ranks 3 and 9. Memory is the median process peak
across the eleven runs per arm.

| Workload | K change | Rust control change | Rust RSS in bytes | K RSS in bytes |
|---|---:|---:|---:|---:|
| Track carry | +113.55% (+53.05% to +160.11%) | +0.14% (-50.43% to +23.01%) | 2,523,136 | 2,523,136 |
| Axis sizing | +23.81% (-1.15% to +46.65%) | -21.24% (-32.46% to +143.04%) | 3,768,320 | 3,719,168 |

[Track carry](summary.json) checks 8,256 cases before timing 524,288
calls per sample. [Axis sizing](sizing.csv) runs 2,000 one-credit
jobs per sample with K always between two Rust runs. The fixed
order leaves sizing sensitive to drift. The second Rust arm moved
−21.24% at the median and the K interval crosses zero. This result
cannot establish parity. The eleven supplementary
[placement edge samples](edges.csv) lack a second Rust control
and are excluded from the 442 pairs.

## Reproduction

Follow the [grid instructions](../../../README.md) in a disposable
archive. Run the root bench and joined-bench commands and the group
benches, including geometry walk-bench, tracks and sizing. Geometry,
placement and sizing leave results under the Cargo target directory.
Keep the process peaks with each run when comparing memory.
