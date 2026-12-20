# Keeping a coordinate in a vector

[Flowline](../layout/README.md) updates two views and returns the
last coordinate. In the [eight-wide implementation](lanes.lsrm)
`v0.s[3]` carries the coordinate. The other three lanes hold
copies. K checks those equalities on entry and every return to
the loop. `dup v5.4s,v3.s[3]` broadcasts a local sum without
allocating a general register. See the
[RFC and results](../../../../llp/0049.017.013.014-vector-carry.rfc.md).

## Reproduce

Use the [Arm64 Darwin setup](../visit/README.md#reproduce).
From the repository root, build the compiler and matching libraries.
Optionally set `LASER_ENTRY_COMPILER` to the compiler you want to pin.

```sh
cargo build --offline -p laser-cli -p laser-ir -p laser-pilot
r=examples/crossing/entry/broadcast
python3 -B "$r/trial_broadcast.py"
python3 -B "$r/trial_broadcast.py" --tree
```

Each run prints its output directory. Use `--link-only` on either
run for selection, final linked comparisons, correctness and proof
without timings. Reanalyze the committed pairs with their adjacent
calibration files using these commands.

```sh
python3 -B "$r/trial_broadcast.py" "$r/broadcast-times.csv"
python3 -B "$r/trial_broadcast.py" "$r/tree-times.csv"
```

The first comparison has sixteen arms. The second has ten and
uses separate placements. Use ratios within a single run and image.

| Arm | First run | Second run |
| --- | --- | --- |
| k, same | Eight widths, two lane broadcasts | [Balanced tree](tree.lsrm), sixteen widths |
| copy | LLVM assembly of k | LLVM assembly of k |
| safe, tuned, vector, other | [Four original Rust controls](../layout/controls.rs) | Same |
| matched | [Rust intrinsics](matched.rs), eight widths | Rust intrinsics, tree |
| expert | [Original assembly](../layout/expert.s) | Same |
| repeat | Safe Rust during calibration, then the fastest Rust median from calibration | Same rule |
| prior | [Original K](../layout/flowline.lsrm) | Absent |
| bridge | Eight widths, two broadcasts through W6 | Absent |
| wide | [Sixteen widths](wide.lsrm), serial vector carry | Absent |
| parallel | [Eight widths](parallel.lsrm), independent totals | Absent |
| tree | Balanced tree | Timed as k |
| scalar | Expert long carry moved through W4 | Absent |

Widths, page cuts and guards follow the [original workload](../layout/README.md#reproduce).
All entries use the same views and output slot. The duplicate and
copy distinguish timing variability from placement sensitivity.
The Rust entries use the original raw view adapter. Only K entries
go through proof and selection. [Lean checks](Checks.lean) and
[command tests](tests.rs) run with `cargo test --offline -p laser-cli
--test outcomes public_entry::broadcast_tests -- --nocapture`.
