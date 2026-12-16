# Integrated grid costs with the shared K interfaces

Keep shipping Rust. Each median in the merged run favored the Rust
solver. K and the host adapter together took 3.62 times as long as
Rust in the ordinary 16-child solve.

The [merged pairs](merged.csv) and [summary](merged.json) use the
grid tree at 465f5bfdb1, including sizing from 549c1a092f. The
[earlier pairs](cost.csv) and [summary](cost.json) include the same
three interfaces before the sizing merge. Every workload has the
same checksum and number of iterations in both runs. Compare each
arm to its paired Rust measurement. Differences between runs cannot
be assigned to the sizing change on this shared host.

## Integrated results

For each workload, the change is 100 × (overlay time / Rust time − 1).
The three change columns give ranks 4, 8 and 12 of 15 paired samples.
Rust repeat is the median change for a second Rust run. The last
two columns give median peak process RSS in bytes from three separate
runs per arm, including runtime and adapter allocations.

| Workload | Rank 4 | Median | Rank 12 | Rust repeat | Rust RSS | Overlay RSS |
|---|---:|---:|---:|---:|---:|---:|
| joined-solve | +249.56% | +261.78% | +289.76% | -0.73% | 3,817,472 | 4,292,608 |
| lane-resume | +158.20% | +404.10% | +604.96% | -0.74% | 4,194,304 | 4,505,600 |
| lane-cold | +163.45% | +171.91% | +431.23% | -1.18% | 4,096,000 | 4,358,144 |
| joined-append | +238.21% | +252.21% | +335.14% | -2.37% | 5,849,088 | 6,062,080 |
| joined-resize | +137.74% | +203.58% | +215.21% | -0.64% | 6,225,920 | 6,062,080 |
| joined-sparse | +230.47% | +243.42% | +246.99% | -1.53% | 5,160,960 | 5,931,008 |
| joined-dense | +113.92% | +164.92% | +318.99% | -0.65% | 5,210,112 | 6,094,848 |
| joined-position | +196.15% | +212.05% | +219.08% | -0.83% | 3,850,240 | 4,096,000 |
| joined-fixed | +826.27% | +889.80% | +1406.17% | -1.11% | 5,341,184 | 5,783,552 |
| joined-flex | +759.11% | +850.73% | +922.54% | +0.41% | 5,226,496 | 5,931,008 |

## Fractional sizing

[Eleven pairs](sizing.csv) each contain 2,000 jobs with one-credit
polls. The [sizing summary](sizing.json) gives changes of +9.52%,
+20.52% and +36.37% at ranks 3, 6 and 9. The Rust repeat median
was +12.89%. Median RSS was 3,833,856 bytes for Rust and
3,833,856 bytes for the sizing overlay. The noise in the repeat
limits any estimate of the isolated slowdown. This result does
not establish parity.

## Reproduction

Run `./check.sh joined-bench` in a clean grid archive. Use a separate
archive for `./sizing/check.sh bench`. On macOS arm64 both runs used
Laser 335a4d45, Exact3 fa6a2bcc and rustc 1.100.1. The integrated
benchmark uses one layout API and the shipping solver source. Both
arms use optimized code, ThinLTO and abort on panic. The workload
includes the host job carrier and every generated K call. The solver
comparison and the sizing comparison overlapped on the shared machine.
