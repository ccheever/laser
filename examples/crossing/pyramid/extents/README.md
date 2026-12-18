# Checked extents across calls

The [experiment](../../../../llp/0049.015.001-reusing-extents.rfc.md)
uses two toolchains and two K sources. `fern` and `prior` compile
the [unchanged submission](../fern/pyramid.lsrk) with the revised and
preceding compiler respectively. `count` and `oldcount` do the same
for [one induction variable](counted.lsrk). Only the row changes.
`repeat` is a second call to `fern`. Natural and tuned Rust and
libyuv use the [original controls](../README.md#recompute).
The compiler author wrote the shorter K loop after the frozen
trial. It cannot count toward an independent win.

## Recompute

Run from this directory with assertions enabled. Ratios are time
in the numerator divided by time in the denominator. Each of two
orders uses four placements, 32 paired processes per placement,
two passes per process, and a rotation through eight arms. The
[estimators](../README.md#recompute) and independent oracle are
unchanged. The second analysis holds positions fixed and jointly
resamples trial numbers across placements.

```sh
python3 -B replay.py
python3 -B run.py | cmp - ratios.txt
python3 -B -c 'import run,sensitivity; sensitivity.block("extents",["count"],["oldcount","fern","tuned","expert"])' | cmp - joint.txt
```

The [verification samples](cost.csv) record 31 measurements after
three warmups for each compiler and program, alternating in random
order. Use the CLI-reported elapsed and Lean milliseconds. The two
peak resident sizes are Darwin time -l observations in bytes for
the verification command and a separate direct replay of the
dumped witness. The table prints medians, not process totals.
The record fixture includes deliberately rejected obligations.

See [raw data](samples.csv), [positions](positions.csv),
[linked function extents](linked.csv) and [hashes](objects.json).
The inspection checks linked symbols and bytes. It does not
establish semantic equivalence to a source function.

## Replicate

Use the pinned libyuv, LLVM tools, macOS Arm64 and Rust settings
from the [primary run](../README.md#replicate). Set `YUV` as there.
Build `de4a1111bb9ed6195276847d58635bf8565300cb` and this revision in
separate trees, each with `cargo build --release --offline -p laser-cli`
and `(cd lean/LaserCheck && lake build)`. Export absolute paths to
the older executable and checker as `PRIOR` and `PRIOR_CHECK`. Use
`LASER` and `LASER_LEAN_CHECK` for the current pair. Keep both pairs
together. The checker relies on matching premise positions.

From this directory run the following in a fresh location.

```sh
set -eu
work="$(mktemp -d)"
export LASER_CACHE_DIR="$work/cache"
python3 -B replay.py "$work/proof"
python3 -Bu run.py "$work/run" "$YUV"
cp records.lsrk check.c "$work"
cd "$work"
"$LASER" verify records.lsrk --explain
"$LASER" build records.lsrk --release --symbol-prefix test_ --emit-abi native --static-lib native/lib.a
clang -O3 -std=c11 -Wall -Wextra -Werror check.c native/lib.a -o check
./check
```

The [record fixture](records.lsrk) contains intentionally failing
calls. Pilot reports arithmetic overflow for several such inputs.
An overflow while evaluating a precondition at a native call site
reports a contract failure. A checked overflow in the body still
reports overflow. [The C assertions](check.c) exercise both,
including a wrapping precondition followed by checked arithmetic.
