# Grid after the sizing and geometry updates

The shipping Rust solver was faster at the median in all ten integrated
workloads. The 16-child solve took 693.53% longer with the K overlay.
Keep shipping Rust.

The [summary](summary.json) records the staged tree merged with
7ed7c602a, Laser 335a4d45, Exact3 fa6a2bcc and rustc 1.100.1 on macOS
arm64. Both builds used the same layout API with release optimization,
panic abort and ThinLTO. The overlay includes bindings and the Rust
job carrier. The crate check ran concurrently on the shared host.

## Integrated workloads

The [150 pairs](pairs.csv) alternate which solver runs first. Each
includes a second Rust measurement as a control. All iteration counts,
orders and checksums match the [prior run](../merge-513a16a27/pairs.csv).
Changes are relative to the first labeled Rust measurement of each
pair. The range gives ranks 4 and 12 of 15. RSS is median peak process
memory over three separate runs per arm.

| Workload | K median | Ranks 4 and 12 | Control median | Rust RSS in bytes | K RSS in bytes |
|---|---:|---:|---:|---:|---:|
| joined-solve | +693.53% | +260.21 to +2866.87% | -0.90% | 3,784,704 | 4,128,768 |
| lane-resume | +218.68% | +47.09 to +631.91% | -8.74% | 4,063,232 | 4,440,064 |
| lane-cold | +226.23% | +119.02 to +348.62% | -2.08% | 4,079,616 | 4,276,224 |
| joined-append | +255.61% | +249.40 to +314.11% | +0.31% | 6,062,080 | 6,209,536 |
| joined-resize | +228.52% | +209.09 to +277.20% | -0.85% | 5,947,392 | 6,471,680 |
| joined-sparse | +233.12% | +173.41 to +262.15% | -8.81% | 5,275,648 | 5,652,480 |
| joined-dense | +182.58% | +117.19 to +236.59% | -1.28% | 5,537,792 | 5,849,088 |
| joined-position | +214.97% | +199.92 to +319.19% | -1.00% | 3,883,008 | 4,046,848 |
| joined-fixed | +817.85% | +635.77 to +1156.07% | -1.79% | 4,997,120 | 5,668,864 |
| joined-flex | +832.82% | +662.41 to +1677.27% | -6.09% | 5,439,488 | 5,996,544 |

## Axis sizing

The [section comparison](sizing.csv) exercises 2,000 fractional-track
jobs per sample with one credit per poll. Both builds disable Cargo LTO.
Across eleven pairs, K changed elapsed time by +82.61% at the median
with ranks 3 and 9 at -34.24% and +115.13%. The Rust control changed
by -8.22% with the same ranks at -56.06% and +26.83%. Median peak RSS
was 3,801,088 bytes for Rust and 3,768,320 bytes for K.
K runs between the two Rust measurements in every round. Fixed order
and shared-host noise limit what this comparison establishes.
