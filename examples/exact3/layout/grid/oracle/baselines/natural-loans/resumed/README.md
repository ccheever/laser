# Retaining a traversal stack

Apply [the original experiment](../live.patch) and then
[the second change](resume.patch) in a scratch copy of the grid directory.

```sh
patch -p1 < oracle/baselines/natural-loans/live.patch
patch -p1 < oracle/baselines/natural-loans/resumed/resume.patch
./geometry/check.sh
./geometry/check.sh walk-bench
./check.sh handoffs
./check.sh joined-bench
```

K tests the natural-height hint before the adapter allocates the node
view. A failed hint test starts a walk. Each outstanding request keeps its
node on the stack with the remaining depth and parent flags. The next
call processes that node again. Older siblings stay retired. The stack
is a 197-word mutable loan, including its size and remaining child credit.
Its contents are private to this walk. The adapter stores the words only
until the synchronous API requests finish. It never edits them.

The [checks](geometry.json) preserved all 3,046 Rust adapter rows and
10,372 comparisons in each target. Both the full tree and the projected
tree have to match Rust. The three execution arms rejected 51 seeded
faults. The experiment has its own measurements and does not raise the
main geometry row's rung.

| Workload | Median Rust ns/call | Median K ns/call | Median paired change | Ranks 4 and 12 | Peak bytes, Rust / K |
|---|---:|---:|---:|---:|---:|
| [Hinted item](natural-item.csv) | 1.3 | 4.5 | +238.52% | +236.36 to +241.45% | 2834432 / 2834432 |
| [Bounded walk](natural-walk.csv) | 156.3 | 817.2 | +420.19% | +418.38 to +437.08% | 2818048 / 3014656 |

The table uses medians of elapsed batch times divided by 2,048 for the
two absolute times. The change column takes the median of paired ratios
before rounding. The two separate builds support a reduction in the cost
of projection. Only the comparisons with shipping Rust were paired.

## Joined checks

The [native overlay](handoffs.json) passed 65 grid tests, 192 enabled
block tests, 2,396 support comparisons, 56 pool cases and 35 release
traces. The two additional ignored block tests gave one pass in each
arm and the same failure on uncached seed 1. The 1,024 [extra layouts](mixed.json)
also matched.

| Workload | Median paired change | Ranks 4 and 12 | Peak bytes, Rust / K |
|---|---:|---:|---:|
| [Ordinary grid](joined-solve.csv) | +36.84% | +35.81 to +44.76% | 3817472 / 3948544 |
| [Lanes with one credit](lane-resume.csv) | +145.07% | +139.12 to +225.73% | 4112384 / 4276224 |
| [Lanes with full budget](lane-cold.csv) | +25.23% | +22.51 to +101.84% | 3997696 / 4177920 |

Each row includes 15 pairs and separate RSS launches. The same-code
control on the ordinary solve had ranks 4 and 12 of −3.54% and
+102.17%. The machine ran other work concurrently. The joined timings
cannot establish the effect of this one change.

## Missing root

The [first random sample](sample-before.tsv) missed one of four
mutations. Removing the out-of-range root check returned zero instead
of preserving the caller's unspent child budget. The harvested walks
always start at a present root. An [extra test](root-case.lsrk)
asks for node 1 in a one-node tree with seven children left to visit.
It expects a false decision and all seven credits, encoded as 14.
The [same four mutations](sample-after.tsv) were then refused.
This separate sample is outside the main coverage counts.

After the two patches, run the following in the scratch copy.

```sh
cat oracle/baselines/natural-loans/resumed/root-case.lsrk >> geometry/oracle/replay.lsrk
python3 oracle/recheck.py geometry
kmutate geometry/natural.lsrk --root . --max 4 --seed 1 --jobs 2 \
  --run 'source "$LANE_ROOT/lane-env.sh" && python3 oracle/recheck.py geometry' \
  --out "$LANE_ROOT/scratch/resume-sample-after.tsv"
```
