# Arrive at one loop from different schedules

[LLP 0049.017.013.007](../../../../llp/0049.017.013.007-joins.rfc.md)
extends the selected Arm64 value model. Use the [same host
requirements](../groups/README.md) and portable definition throughout.

```sh
v=examples/crossing/entry
target/debug/laser build "$v/visit/lift.lsrk" --release --prove-asm \
  --machine-entry "$v/joins/middle.lsrm" --observe-values \
  --emit-abi checked --static-lib checked/lib.a --json
```

* [Direct](lift.lsrm) skips vector setup for fewer than eight pairs.
  [Repair](repair.lsrm) preserves the scalar mask and its broadcast.
  [Ribbon](ribbon.lsrm) carries two named lanes.
* [Middle](middle.lsrm) handles four more pairs before the scalar
  remainder. It can take this path directly from entry or after bulk
  work. In either case W4 must contain the total when it arrives.
* [Alternate](alternate.lsrm) switches between two and three pairs.
  See the [author exercise](author.md). [Wide](wide.lsrm) uses
  302 words, including one helper called ten times per full cycle.

A declaration fixes a word count, its optional interval and the live
physical representation. A progressing edge to another group must advance both views and
decrease the count by exactly its width. A path which consumes nothing
can pass to a later declaration. Order those declarations accordingly.
Both kinds of edge must establish the target's facts and projected
values. A normal return needs zero unprocessed pairs. The
[last window](../returns/README.md) may finish without advancing dead
cursors or the physical count. The short second view
has a separate immediate return check. Compare each reported
`group_points` PC with the expanded code, measured in words from entry.

Use the [group prerequisites](../groups/README.md), including the Lean
checker, Python blake3, native libraries and LLVM tools. Run
`python3 -Bu examples/crossing/entry/joins/trial_joins.py` for two
linked orders and timings. It prints a temporary output directory.
Run the same script with the path to `join-times.csv` to reanalyze it
alongside `join-calibration.csv`.

Lift's timed K arm is Middle. Direct and its independently assembled
control, the older scalar-seed schedule, safe Rust and explicit NEON
with and without a four-pair remainder compete in the same blocks.
Repair times its direct path. The two other Lift schedules and Ribbon
are correctness checks. Size 0 shuffles lengths 0 through 21. Size 4
shuffles 4 through 7. Free calls reuse the initial seed, chained calls
pass the preceding result. Both write all results during timing and compare them and the two
complete buffers after timing.
