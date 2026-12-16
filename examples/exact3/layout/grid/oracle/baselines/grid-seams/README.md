# Integrated grid costs with the shared K interfaces

Keep shipping Rust. In the ordinary 16-child solve K and the host
adapter took 3.62 times as long as the shipping solver at the median.

The [current pairs](overflow.csv) and [summary](overflow.json) use
df61003789 after the sizing overflow changes. Checksums, iteration
counts and arm order match the previous 150 pairs. The runs used
the same machine as the concurrent group checks. Even rank 4 of 15
favors Rust for every integrated workload. All ten median peak RSS
comparisons also favor Rust.

The [earlier pairs](adoptcost.csv) and [summary](adoptcost.json) use
c22aa7543e with both groups' published coverage loan and the updated
layout cursor. The [previous pairs](cost7.csv) and [summary](cost7.json)
use 3ea90ba12e before this merge. Both use compiler 3214567e. The first
two comparisons on 335a4d45 cover [the initial assembly](cost.json)
and [the sizing merge](merged.json). Their raw data are in
[cost.csv](cost.csv) and [merged.csv](merged.csv). Each workload has
identical iteration counts and checksums across the four runs. Host
load differed. Compare each arm with Rust in the same pair.

## Integrated results

For each workload, the change is 100 × (overlay time / Rust time − 1).
The three change columns give ranks 4, 8 and 12 of 15 paired samples.
Rust repeat is the median change for a second Rust run. The last
two columns give median peak process RSS in bytes from three separate
runs per arm, including runtime and adapter allocations.

| Workload | Rank 4 | Median | Rank 12 | Rust repeat | Rust RSS | Overlay RSS |
|---|---:|---:|---:|---:|---:|---:|
| joined-solve | +257.37% | +261.91% | +305.35% | -0.98% | 3,883,008 | 4,276,224 |
| lane-resume | +222.42% | +229.75% | +313.72% | +10.26% | 4,128,768 | 4,440,064 |
| lane-cold | +116.89% | +157.72% | +177.81% | -3.54% | 4,096,000 | 4,325,376 |
| joined-append | +215.09% | +282.29% | +315.59% | -3.55% | 6,144,000 | 6,389,760 |
| joined-resize | +195.21% | +216.66% | +252.36% | +2.55% | 6,307,840 | 6,488,064 |
| joined-sparse | +171.39% | +242.48% | +317.24% | -2.96% | 5,210,112 | 6,045,696 |
| joined-dense | +112.06% | +171.86% | +191.34% | -0.21% | 5,537,792 | 6,012,928 |
| joined-position | +162.81% | +216.14% | +291.61% | -1.73% | 3,784,704 | 4,030,464 |
| joined-fixed | +748.55% | +905.30% | +1042.04% | +2.07% | 5,554,176 | 6,111,232 |
| joined-flex | +532.84% | +862.21% | +1014.47% | -2.95% | 5,144,576 | 5,832,704 |

### Prior integrated run on c22aa7543e

| Workload | Rank 4 | Median | Rank 12 | Rust repeat | Rust RSS | Overlay RSS |
|---|---:|---:|---:|---:|---:|---:|
| joined-solve | +255.69% | +265.54% | +284.77% | -0.51% | 3,866,624 | 4,276,224 |
| lane-resume | +153.73% | +235.77% | +357.27% | -1.79% | 4,177,920 | 4,423,680 |
| lane-cold | +161.37% | +165.00% | +193.12% | -0.34% | 4,046,848 | 4,325,376 |
| joined-append | +245.04% | +256.49% | +945.10% | -2.05% | 6,094,848 | 6,127,616 |
| joined-resize | +195.30% | +198.42% | +203.68% | -1.52% | 6,193,152 | 6,225,920 |
| joined-sparse | +232.65% | +237.04% | +576.28% | -0.90% | 5,079,040 | 5,750,784 |
| joined-dense | +101.74% | +211.23% | +380.08% | +8.09% | 5,505,024 | 5,799,936 |
| joined-position | +199.00% | +212.48% | +1859.08% | -1.79% | 3,833,856 | 4,128,768 |
| joined-fixed | +951.09% | +1172.76% | +1893.90% | +0.38% | 4,947,968 | 5,718,016 |
| joined-flex | +853.26% | +1217.00% | +1671.06% | +0.52% | 5,079,040 | 5,701,632 |

## Fractional sizing

The [current set](sizing-overflow.csv) uses df61003789. The [repeat](overflow-repeat.csv)
uses the same two executables. Both summaries include sample,
driver and executable hashes. The two Rust repeats have opposite
signs and the second spread crosses zero. Neither set resolves
parity for the section.
The [previous first set](sizing-joined.csv) and [repeat](sizing-repeat.csv)
use the same [binaries](sizing-manifest.json). Each has 11 pairs of
2,000 jobs with one-credit polls. The overlay contains the sizing
and placement owners. Ranks 3, 6 and 9 describe changes within each
set. The last two columns show median process peaks in bytes.

| Set | Rank 3 | Median | Rank 9 | Rust repeat median | Rust RSS | Overlay RSS |
|---|---:|---:|---:|---:|---:|---:|
| [sizing-overflow](sizing-overflow.json) | +16.73% | +50.83% | +80.40% | +30.31% | 3,784,704 | 3,784,704 |
| [overflow-repeat](overflow-repeat.json) | -23.04% | +3.22% | +52.72% | -12.70% | 3,768,320 | 3,735,552 |
| [sizing-joined](sizing-joined.json) | -78.77% | -53.30% | +136.73% | +25.46% | 3,833,856 | 3,719,168 |
| [sizing-repeat](sizing-repeat.json) | +8.87% | +16.07% | +27.70% | +1.07% | 3,833,856 | 3,719,168 |

The earlier sizing-only [pairs](sizing7.csv) and [summary](sizing7.json)
used 3214567e before both publications. The [older pairs](sizing.csv)
and [summary](sizing.json) used 335a4d45. The change in what the overlay
includes prevents isolating compiler cost. No timing result here
establishes parity.

## Reproduction

At df61003789, run `./check.sh joined-bench` and `./check.sh sizing-bench`
in clean grid archives. For the recorded integrated run the same
[benchmark](../../bench.py) reused the freshly built session libraries
from the independent shared interface check. The earlier integrated
and section drivers used c22aa7543e and c31a556c02 respectively. Both use Laser 3214567e,
Exact3 fa6a2bcc and rustc 1.100.1 on macOS arm64. The integrated
comparison compiles the pinned Rust source and the adapter with the
same optimized flags, ThinLTO and abort on panic. Both arms use
one layout API. The section benchmark disables LTO for both arms.
It runs two warmups and records the Rust repeat as a separate control.
The current repeat ran while groups were active. The older repeat
ran after those groups finished.
