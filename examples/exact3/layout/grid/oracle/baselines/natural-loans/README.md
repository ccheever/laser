# Natural-height projection experiment

[The candidate](live.patch) replaces the last four tree helpers in a
scratch solver. K requests node facts, immediate child slots or row
descriptors. The API projection replies with the requested data. A
decision includes the unused child credit. A request carries its kind
and slot. Only a child list that fits the remaining credit may enter the
table. A solve holds at most 65 node slots and uses at most two requests
per slot.

The tests compare K's full and incremental views with the Rust answer.
They include 64 and 65 siblings, depth 12 and 13, a short child budget,
nested row types, floats, text, positioning and reversed parent axes.
The main overlay keeps the established geometry boundary. The
[geometry evidence](geometry.json) and [native results](handoffs.json)
here belong only to this variant.

To reproduce, copy the grid checkout to an empty scratch directory and
run these commands from that copy with the same environment as the
[main check](../../../README.md#reproduce). The patch applies to the
grid directory. It leaves the pinned source tree unchanged.

```sh
patch -p1 < oracle/baselines/natural-loans/live.patch
./geometry/check.sh
./geometry/check.sh walk-bench
./check.sh handoffs
./check.sh joined-bench
```

The two helper workloads each take 2,048 calls on trees with 0, 1, 2,
7, 31, 32, 64 and 65 immediate block children. They compare the original
Rust functions with the proposed K projection in the same release
binary. The item path can accept a hint immediately. The walk path
starts with 64 credits and a depth of 12. Checksums include remaining
credit and the answer. Each job alternates the first implementation
over 15 pairs. RSS samples use separate processes.

The candidate restarts from the root for each request. A resumable
K stack could keep the current parent, next child and available credit
while a request is outstanding. That would avoid revisiting earlier
siblings and let the adapter lend just the reply.

The [joined grid solve](joined-solve.csv) took 37.84% longer at the
median than shipping Rust, with ranks 4 and 12 of +36.44% and +46.90%.
Median peak RSS was 3,833,856 bytes for Rust and 3,997,696 for K.
The [resumed](lane-resume.csv) and [full-budget](lane-cold.csv) lane
solves took 136.38% and 23.66% longer, respectively. All 1,024 extra
tree comparisons passed. These workloads include other solver changes.
They cannot identify a cost specific to the natural-height walk.

The [resumable version](resumed/README.md) tests that approach on the
same inputs. It includes an early check for a conclusive hint.
