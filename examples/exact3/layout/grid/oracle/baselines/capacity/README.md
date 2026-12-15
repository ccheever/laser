# Geometry input allocation trial

This experiment changes the allocation size of temporary Rust input
vectors. It leaves the K functions, word layout, result handling,
calculation order and limits alone. The [patch](trial.patch) uses
`Vec::with_capacity` before appending the same fields. The style input
starts with room for 144 words, the box reply projection with 40 and
the node input with 44. Short fixed projections reserve the length of
the corresponding request. Each vector can grow normally.

## How to repeat

Use two disposable copies of the grid directory at 077963594 with the
toolchain and Rust checkout in the [grid instructions](../../../README.md).
Save this patch and compare.py outside those copies. Apply the patch
from the second copy's grid root with `git apply --no-index` and the
path to the patch. Run the following in each copy with separate Cargo
targets. Keep the scratch outputs. The grid runner in a lane sources
its own environment and creates a fresh work directory on each run.

```sh
./check.sh handoffs
./check.sh matrix
./check.sh joined-bench
./geometry/check.sh bench
./geometry/check.sh walk-bench
```

Use the two joined-bench work directories containing lane_timing for
the direct comparison. The third argument names a new file.

```sh
python3 compare.py "$DEFAULT_WORK" "$RESERVED_WORK" comparison.tsv
```

The checked-in results used the solver at f33ada5af and the updated
natural-height benchmark at 077963594. The two installed solver source
trees differed only in geometry.rs and wire.rs. The ordinary
[matrix](matrix.json), [live handoffs](handoffs.json) and [mixed
lane comparisons](mixed.json) matched the original results byte for
byte. The two normally ignored block tests kept the same outcomes.
This variant has no separate full mutation or sanitizer run.

## Timings against optimized Rust

These 210 pairs follow the [grid study](../../../research.md).
The ranges show ranks 4 and 12 of the percentage changes. The RSS
columns show median peak process bytes from three runs per arm.
Checksums and iteration counts match the unmodified comparison on
each workload. Alignment is an unchanged control.

| Workload | Median change | Ranks 4 and 12 | Rust control median | Rust RSS in bytes | K RSS in bytes |
|---|---|---|---|---|---|
| [alignment](alignment.csv) | +164.53% | +138.57 to +246.91% | -0.11% | 2,621,440 | 2,637,824 |
| [solve](solve.csv) | +90.49% | +41.76 to +134.61% | +0.47% | 3,866,624 | 4,014,080 |
| [natural-item](natural-item.csv) | +2202.98% | +1631.48 to +2434.46% | -0.46% | 2,883,584 | 2,932,736 |
| [natural-walk](natural-walk.csv) | +3312.48% | +2590.17 to +3927.11% | +0.21% | 2,867,200 | 3,145,728 |
| [joined-solve](joined-solve.csv) | +133.15% | +128.57 to +163.16% | -1.33% | 3,833,856 | 4,063,232 |
| [lane-resume](lane-resume.csv) | +206.59% | +198.85 to +325.25% | +0.17% | 4,161,536 | 4,440,064 |
| [lane-cold](lane-cold.csv) | +96.20% | +74.45 to +303.48% | -0.25% | 4,096,000 | 4,292,608 |
| [joined-append](joined-append.csv) | +124.70% | +92.31 to +231.74% | -3.73% | 5,685,248 | 5,816,320 |
| [joined-resize](joined-resize.csv) | +102.40% | -16.33 to +107.70% | -2.02% | 5,996,544 | 6,111,232 |
| [joined-sparse](joined-sparse.csv) | +113.08% | +20.58 to +139.72% | +0.30% | 5,177,344 | 5,865,472 |
| [joined-dense](joined-dense.csv) | +88.65% | +72.81 to +91.90% | -0.20% | 5,373,952 | 5,783,552 |
| [joined-position](joined-position.csv) | +131.26% | +125.57 to +204.37% | -1.75% | 3,801,088 | 4,079,616 |
| [joined-fixed](joined-fixed.csv) | +436.86% | +367.84 to +457.24% | +0.41% | 5,210,112 | 5,390,336 |
| [joined-flex](joined-flex.csv) | +375.35% | +329.48 to +452.72% | -2.19% | 5,226,496 | 5,668,864 |

## Direct comparison between the two builds

[The driver](compare.py) runs both binaries in alternating order for
six rounds. The [raw data](interleaved.tsv) contain 1,800 rows across
ten workloads. Within each round, take the median of 15 elapsed times
in each binary and compute the percentage change from default to
reserved space. Negative numbers mean the reserved build took less
time. The last column repeats this calculation on the unchanged Rust
reference in both binaries. Ranges give the minimum and maximum over
six rounds and describe the observed variation.

| Workload | Median change | Range | Rust control median and range |
|---|---:|---:|---:|
| joined-solve | -45.06% | -61.60% to -21.67% | +0.89% (-11.39% to +5.44%) |
| lane-resume | -21.69% | -46.70% to +70.74% | -1.90% (-3.40% to -0.25%) |
| lane-cold | -33.43% | -42.49% to -31.50% | +3.48% (-23.55% to +25.20%) |
| joined-append | -28.39% | -38.69% to -11.76% | +3.69% (+0.82% to +17.45%) |
| joined-resize | -25.69% | -47.31% to +0.86% | +3.68% (-23.27% to +81.78%) |
| joined-sparse | -34.42% | -37.37% to -32.34% | -1.87% (-4.19% to +4.06%) |
| joined-dense | -30.78% | -35.14% to -27.19% | +0.56% (-1.64% to +4.12%) |
| joined-position | -28.82% | -29.74% to -23.10% | -2.60% (-16.35% to +4.56%) |
| joined-fixed | -46.62% | -55.93% to -40.39% | +1.39% (-12.24% to +10.21%) |
| joined-flex | -46.11% | -54.28% to -32.71% | +0.47% (-12.09% to +36.02%) |

All ten medians fell. The direction held for all six rounds on eight
workloads. Resumed lanes and resize both had at least one reversal.
Control variability and code layout can affect individual results.
This is evidence for reducing input preparation work, with no claim of
Rust parity. The default remains the version with the complete replay,
ownership and mutation checks.
