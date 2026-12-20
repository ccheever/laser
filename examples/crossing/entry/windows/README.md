# Reuse one machine block at several lengths

[Window](window.lsrm) implements [Delta](../frames/delta.lsrk).
It writes the live values to the old array and the differences
to the live array. Each changed word contributes once to the sum.
Consider an input with six pairs left.

| Window | Loaded indices | Count these indices |
| --- | --- | --- |
| First | 0, 1, 2, 3 | 0, 1 |
| Last | 2, 3, 4, 5 | 2, 3, 4, 5 |

Both windows read the original values before either writes. The
overlapping stores agree. The first window contributes only the
first `n-4` lanes. The other contributes all four. This relies on
the opt-in final-value observation for exclusive ordinary storage.
It would change an observable trace of reads and writes.

```text
	group last cases remaining w1 in 4..<8 carry count=w4
```

The compiler checks one body with each of four incoming lengths.
The entry must establish the interval. In the body, subtract four
from the incoming count and use the result to locate the last quad.

```text
	last:
		sub w6,w1,#4
		ldr q0,[x0]
		add x7,x0,w6,uxtw #2
		ldr q1,[x2]
		add x8,x2,w6,uxtw #2
```

The proof knows how far each cursor moved. The program still has
the original register operations. [Expanded](expanded.lsrm)
dispatches to four different tails instead. [Carried](carried.lsrm)
accumulates vector counts across groups before the final reduction.
[Twist](twist.lsrk) uses a different transform, computes the sum of
the original first array, and hands off to a result block. See
[its machine body](twist.lsrm) and [the independent briefs](author.md).

## Reproduce

Use the [Arm64 Darwin setup](../visit/README.md#reproduce) with
Python and `blake3`. From the repository root run

```sh
cargo build --offline -p laser-cli -p laser-ir -p laser-pilot
r=examples/crossing/entry/windows
python3 -B "$r/trial_windows.py"
python3 -B "$r/trial_windows.py" "$r/window-times.csv"
```

Set `LASER_ENTRY_COMPILER` to pin a binary. The first run prints
its scratch directory. Use `--link-only` to skip timing. The second
run reanalyzes the committed data with the adjacent calibration.
The harness checks the final linked words in two placements and
compares each K function with the same instructions assembled by
LLVM. Every active implementation runs against Pilot and the wide
oracle before timing. Times include calls through the same ABI.

For Delta, `k` means Window, `previous` means [Both32](../effects/both.lsrm),
and `overlap` matches Window in Rust. `deferred` and `parallel`
accumulate across quads in one or four vectors. `front` moves
overlap to the prefix before a SIMD loop. For Twist, `k` uses
scalar pairs, `pairs` matches the partition in Rust, and `vector`
uses four SIMD accumulators. Each `expert` is a separate assembly
submission. `copy` uses LLVM, `same` repeats the K address and
`repeat` repeats the Rust address picked during calibration.
Width zero denotes shuffled lengths 0 through 21, except for
`empty` which calls only with zero length.

See [LLP 0049.017.013.011](../../../../llp/0049.017.013.011-counted-windows.rfc.md)
for the decision, evidence, verification scope and limits.
