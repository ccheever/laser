# Android session experiment

## Chart scrub

The oracle compiles the original chart fixture and records selected target
indices for the test pointers, midpoint ties, nonfinite pointers, repeated
coordinates and seeded probes. K partitions by a strict comparison then
chooses the left neighbor on a tie. A Rust String prevents treating a
public target slice as a K numeric slice. K can request one probe at a
time across the ABI without copying the chart.

The workload is 100,000 queries on 4,096 fixed targets, nine alternating
pairs, nanoseconds per batch and a checked sum. [Samples](oracle/bench.txt)
include a combined process peak and the live input allocations. The Rust
path uses full target rows and K uses packed x words. Neither lookup
allocates. This isolates search, excludes conversion and does not measure
the integrated ABI. K was generally slower. Shared-machine noise was high.
There is no parity claim.
