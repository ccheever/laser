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
