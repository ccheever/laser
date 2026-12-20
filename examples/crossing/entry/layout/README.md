# Flowline

[The portable K loop](flowline.lsrk) edits two arrays. At each
index the new width is the old width plus the adjustment. The new
coordinate is the previous coordinate plus this width. Store it
over the adjustment. Arithmetic wraps at 32 bits. A short second
view leaves both arrays and the incoming coordinate unchanged.
See [the assignment](brief.md) for the exact contract and
[the experiment](../../../../llp/0049.017.013.013-layout-pages.rfc.md)
for the results.

[The K machine entry](flowline.lsrm), [Rust controls](controls.rs)
and [expert assembly](expert.s) are independent submissions.
Only K goes through compiler selection. All use ordinary exclusive
initialized storage and a separate result slot. Callers must
satisfy the [host premises](../../../../crates/laser-cli/src/prove_asm/entry/cursors.lean).

## Reproduce

Use the [Arm64 Darwin setup](../visit/README.md#reproduce).
With the pinned Lean checker on the configured path, run from
the repository root.

```sh
cargo build --offline -p laser-cli -p laser-ir -p laser-pilot
r=examples/crossing/entry/layout
python3 -B "$r/trial_layout.py"
python3 -B "$r/trial_layout.py" "$r/layout-times.csv"
```

The first Python command prints its output directory and runs both
link orders. Use `--link-only` to skip timings. Set
`LASER_ENTRY_COMPILER` to pin a separate compiler with matching
Rust libraries. The second Python command reanalyzes both checked-in
CSV files. Each row retains order and times for all ten arms.

| Arm | Entry |
| --- | --- |
| k, same | One selected K address |
| copy | LLVM assembly of the same K instructions |
| safe | Mutable Rust zip |
| tuned | Safe Rust, fixed chunks and sliding sums |
| vector | Rust NEON, rolling sums |
| other | Rust NEON, independent local scans |
| expert, encore | One handwritten Arm64 address |
| repeat | Safe Rust in calibration, then the calibration winner |

Width zero in the CSV denotes shuffled lengths 0 through 33.
`dense` and `sparse` use independent origins. `pages` feeds the
returned coordinate directly into the next page. `short` includes
short scratch on either or both pages, except at 1,048,576 where
one page always has sufficient scratch. `left`, `right` and
`both` separate those cases at 257. The tabulation is by total
input length, including unprocessed elements.

## Reuse the proof

[Serial.lean](Serial.lean) checks the transition for an arbitrary
one-carry scan. [Slicing.lean](Slicing.lean) derives permissions
for adjacent subviews and compares their combined observation with
one full call. The input views must fit for that theorem. A separate
theorem handles independent pages, including short ones. The harness
appends these proofs, a program-specific arithmetic rule, the
[connection](Connect.lean.in) and [examples](Witness.lean.in)
to an unchanged compiler selection. It replays the result in Lean.
This supplemental check establishes equality in the entry model.
Physical calling and lifetime obligations remain with the host.

To replay the same proof for the previous [Twist](../intervals/README.md)
entry, create a fresh selection and change only the arithmetic rule.

```sh
d=$(mktemp -d)
"${LASER_ENTRY_COMPILER:-${CARGO_TARGET_DIR:-target}/debug/laser}" build \
  "$r/../windows/twist.lsrk" --release --prove-asm --observe-values \
  --machine-entry "$r/../intervals/exact.lsrm" --symbol-prefix exact_ \
  --emit-abi "$d/twist" --static-lib "$d/twist/lib.a" --json
python3 -B "$r/trial_layout.py" --twist "$d/twist/selection.lean"
```
