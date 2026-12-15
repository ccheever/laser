# Grid measurements with compiler 91ed8193

All ten integrated workloads favored optimized Rust. In the 16-child
solve the K overlay took 337.60% longer at the median. The high end
of the range varied sharply on the shared machine. Keep shipping Rust.

This run used the grid sources from a clean archive of e195c7c2d. The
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
| repeat-template | -29.79% | -37.87 to -14.00% | +8.51% | 3,112,960 | 2,736,128 |
| block | +0.67% | -0.87 to +1.32% | +0.15% | 5,029,888 | 4,997,120 |
| alignment | +228.15% | +216.02 to +231.96% | -0.01% | 2,621,440 | 2,637,824 |
| solve | +229.63% | +180.28 to +252.55% | -0.62% | 3,932,160 | 4,046,848 |
| natural-item | +3358.84% | +2467.84 to +4350.21% | -0.01% | 2,867,200 | 2,965,504 |
| natural-walk | +2958.98% | +2803.61 to +3192.92% | -1.28% | 2,867,200 | 3,162,112 |
| placement | +69.07% | +68.32 to +69.86% | -0.22% | 3,063,808 | 2,981,888 |
| waterfall | +258.12% | +195.66 to +480.40% | +0.83% | 2,506,752 | 2,523,136 |
| columns | +186.53% | +183.99 to +188.00% | -0.16% | 2,490,368 | 2,506,752 |
| section-append | +7.90% | -1.53 to +12.67% | -0.51% | 5,652,480 | 5,619,712 |
| section-resize | +17.70% | -3.02 to +24.52% | +3.30% | 5,931,008 | 5,914,624 |
| section-sparse | +22.52% | +18.63 to +27.30% | +0.57% | 5,308,416 | 5,341,184 |
| section-dense | +10.62% | -0.67 to +16.06% | -1.99% | 5,603,328 | 5,488,640 |
| section-position | +15.15% | +8.64 to +33.64% | -1.56% | 3,784,704 | 3,817,472 |
| section-fixed | +42.82% | +20.55 to +61.13% | -2.70% | 5,341,184 | 5,292,032 |
| section-flex | +35.69% | +31.40 to +46.40% | +0.15% | 5,144,576 | 5,603,328 |
| section-flow | +17.25% | +15.65 to +79.22% | +0.11% | 3,817,472 | 3,817,472 |
| section-frame | +12.80% | -1.75 to +15.34% | +0.14% | 3,833,856 | 3,817,472 |
| joined-solve | +337.60% | +249.69 to +481.80% | +0.24% | 3,817,472 | 4,161,536 |
| lane-resume | +202.86% | +142.05 to +220.98% | +1.45% | 4,161,536 | 4,407,296 |
| lane-cold | +146.24% | +103.72 to +160.72% | -6.65% | 3,981,312 | 4,161,536 |
| joined-append | +256.29% | +210.88 to +426.19% | +3.94% | 5,832,704 | 6,193,152 |
| joined-resize | +226.36% | +145.28 to +458.68% | -1.65% | 5,947,392 | 6,307,840 |
| joined-sparse | +227.59% | +222.47 to +480.29% | -1.24% | 5,341,184 | 5,898,240 |
| joined-dense | +165.43% | +128.87 to +188.99% | +0.59% | 5,324,800 | 5,947,392 |
| joined-position | +202.44% | +196.57 to +214.81% | -0.66% | 3,768,320 | 4,046,848 |
| joined-fixed | +1162.87% | +781.69 to +2269.09% | -1.18% | 5,439,488 | 5,996,544 |
| joined-flex | +1025.86% | +336.91 to +1692.66% | -22.53% | 5,373,952 | 5,783,552 |

The sample order, iteration counts and checksums of all 420 pairs
match the [previous run](../merge-74a884c05/pairs.csv). Rank 4 is
positive on every integrated workload. In the ordinary solve the
Rust control ranged from −18.83% to +12.82% at the same ranks. The
wide interval for K limits precision on the size of the slowdown.

## Track and sizing timings

The remaining 22 pairs use eleven samples per workload. Each entry
gives the median and ranks 3 and 9. Memory is the median process peak
across the eleven runs per arm.

| Workload | K change | Rust control change | Rust RSS in bytes | K RSS in bytes |
|---|---:|---:|---:|---:|
| Track carry | +4.07% (-22.47% to +97.03%) | -38.75% (-69.72% to -10.11%) | 2,523,136 | 2,523,136 |
| Axis sizing | +4.86% (-10.02% to +33.21%) | -7.02% (-15.41% to +29.52%) | 3,735,552 | 3,768,320 |

[Track carry](summary.json) checks 8,256 cases before timing 524,288
calls per sample. [Axis sizing](sizing.csv) runs 2,000 one-credit
jobs per sample with K always between two Rust runs. The fixed
order leaves sizing sensitive to drift. The eleven supplementary
[placement edge samples](edges.csv) lack a second Rust control
and are excluded from the 442 pairs.

## Reproduction

Follow the [grid instructions](../../../README.md) in a disposable
archive. Run the root bench and joined-bench commands and the group
benches, including geometry walk-bench, tracks and sizing. Geometry,
placement and sizing leave results under the Cargo target directory.
Keep the process peaks with each run when comparing memory.
