# Borrow epochs only without a bookmark

This is a separate experiment against the committed incremental solver
at 4f5c965b0. The K [change](lookup.patch) uses one spare word in the
existing 240-word trial. K requests a previous-child epoch, identity
and patch flag only for an unbookmarked resize inside the dirty range.
The first scan to establish that range stays intact. All other picks
still borrow the previous placement and saved item when needed.

## Counts

The [instrumented run](original.json) observed 10,887 old-placement
epoch reads in 222 patch trials during 256 resize edits. Every one had
a matching bookmark. Of those 10,887 placements the solver needed
1,004 child solves. It reached convergence 17 times. The [candidate](candidate.json)
removed all 10,887 reads. The action histograms and checksums matched
on all 16 batches. Neither append run used these reads.

Each raw row contains the append flag, seed, checksum and counters.
Counters 0 through 50 are indexed by 17 times the zero-based mode plus
the request code. The final three count old-placement epoch reads,
those with a bookmark and those past the dirty interval without a
bookmark. Each tree resets its counters after the initial solve.

The [checks](evidence.json) covered 2,437 Rust rows and 32 traces on
three execution arms and Wasm. The extra trace requires the read
inside an unbookmarked interval and forbids it just beyond. All 51
fixed mutations were rejected. The [handoffs](handoffs.json) matched
the main run, including 65 grid passes, 192 enabled block passes,
21 ignored and the shared uncached seed 1 failure on a separate
ignored test. The [1,024 extra layouts](mixed.json) matched as well.
This directory contributes no additional coverage.

## Costs

The [direct comparison](direct.csv) alternates the current and proposed
builds for 31 pairs per workload. Each arm runs 2,048 individual edits.
The third launch repeats the current build. The two timed executables
omit the counters. Ranks 10 and 22 are from the paired changes.

| Workload | Candidate median | Ranks 10 and 22 | Control median |
|---|---:|---:|---:|
| Append | +4.68% | −1.07 to +7.54% | +1.86% |
| Resize | −0.77% | −4.45 to +2.94% | −2.61% |

The [Rust comparisons](../../../research.md#transaction-measurements)
use the same driver, timing region and RSS method as the main build.
These 15-pair samples ran separately from the main table.

| Candidate against Rust | Change | Ranks 4 and 12 | Median peak bytes Rust / K |
|---|---:|---:|---:|
| [Section append](section-append.csv) | +8.58% | −1.12 to +41.45% | 5619712 / 5963776 |
| [Section resize](section-resize.csv) | +17.97% | +7.50 to +53.95% | 5767168 / 6012928 |
| [Joined append](joined-append.csv) | +29.27% | +26.74 to +36.66% | 5767168 / 5668864 |
| [Joined resize](joined-resize.csv) | +47.70% | +32.99 to +68.77% | 5668864 / 5783552 |
| [Ordinary solve](joined-solve.csv) | +35.63% | +30.79 to +37.98% | 3817472 / 3915776 |
| [One credit](lane-resume.csv) | +150.01% | +116.33 to +177.35% | 4096000 / 4374528 |
| [Full budget](lane-cold.csv) | +23.01% | +21.92 to +27.47% | 4046848 / 4177920 |

The extra read is measurable as work. Its removal did not reliably
improve elapsed time in either workload. Keep the current experiment
unchanged and keep shipping Rust.

## Reproduce

Run the main `./check.sh joined-bench` and save its build directory.
It is the directory containing tx_timing and joined-release under
CARGO_TARGET_DIR. Apply the patch in a second scratch checkout of the
same grid directory and save the equivalent candidate directory. Use
separate target directories to distinguish concurrent builds.

```sh
patch -p1 < oracle/baselines/epoch/lookup.patch
./lane_updates/check.sh
./check.sh handoffs
./lane_updates/check.sh bench
./check.sh joined-bench
```

From the main grid directory, set CURRENT and CANDIDATE to the two
build directories. The driver compiles temporary copies of the
adapter and benchmark. The Rust layout library is shared within
each build.

```sh
study=oracle/baselines/epoch
python3 "$study/profile.py" "$CURRENT" "$study/original.json"
python3 "$study/profile.py" "$CANDIDATE" "$study/candidate.json"
python3 "$study/profile.py" "$CURRENT" "$study/direct.csv" --compare "$CANDIDATE"
```

### Additional fault sample

The [initial sample](sample-before.tsv) on this candidate changed one
inequality in the movement test to equality. A move to another lane
still replaced the old placement, so the old trace missed the fault.
The shared test now checks two same-lane picks. One needs no writes.
The next moves down nine units and must request both child and item
updates. The [same sample](sample-after.tsv) was then fully rejected.
Use the strengthened lane_updates/oracle/trace.lsrk in both copies.
The patch does not edit that file.

```sh
kmutate lane_updates/step.lsrk --root . --max 4 --jobs 1 --seed 1 \
  --run 'source "$LANE_ROOT/lane-env.sh" && ./lane_updates/check.sh replay'
```
