# Return after the last edit

[LLP 0049.017.013.009](../../../../llp/0049.017.013.009-final-transfer.rfc.md)
extends Arm64 selection for [grouped values](../groups/README.md).
The same host requirements apply, including initialized disjoint
views, exclusive edits and a separate output. The examples opt into
final values on both the source and command lines.

[Instruction effects](../effects/README.md) adds flag-setting word
arithmetic, conditional increment, zero branches and grouped loads
and stores that update a cursor.

## Schedule a comparison

A compare takes a snapshot. Use the snapshot on either path after
a jump, zero-test branch, arithmetic, loads, stores or SIMD work
that preserves NZCV. Each `csel` reads its own current source words.
In [Delta](delta.lsrm) a store separates the scalar compare from
the select. A vector addition separates a count test from `b.hs`.
Use `cmp wN,#0` for a select and an immediate unsigned comparison
for `b.lo` or `b.hs`. Keep the initial view-length test and its
branch together. Do another compare after a procedure call or a
declared group. An ordinary label doesn't end the snapshot.

## Finish a group

In [Duo](duo.lsrm), a private helper computes the first difference.
The group starts with at least two pairs. Comparing against three
before the stores means the taken branch has exactly two. Both
stores on each side and the final sum must match two portable
steps. Return through the normal result store, status and epilogue.
No need to advance pointers or subtract two from a count that is
dead. The continuing edge still has to advance all three. Guard
both views before the first access, even if the exact exit count
will only become known later.

[Direct](direct.lsrm) uses straight-line groups for one, two and
three remaining pairs. [Flat](flat.lsrm) takes one scalar loop
for all lengths below 32 and keeps `w9=1` across iterations.
[Brief](brief.lsrm) retains the alternative explicit width-zero
result point. All implement the [same Delta](../frames/delta.lsrk).
[Undo](undo.lsrm) restores both inputs and checksums the original
first view. See the [author prompts](author.md).

## Reproduce

Use the [Arm64 Darwin prerequisites](../visit/README.md#reproduce)
and Python with `blake3`. From the root run

```sh
cargo build --offline -p laser-cli -p laser-ir -p laser-pilot
r=examples/crossing/entry/returns
python3 -B "$r/trial_returns.py"
python3 -B "$r/trial_returns.py" "$r/return-times.csv"
```

The first invocation prints the scratch directory. Pin a separate
compiler with `LASER_ENTRY_COMPILER`. Use `--link-only` to stop
after checking two linked images and running the correctness cases.
The second invocation reanalyzes the checked-in timings. Keep the
calibration file beside the timing file. Size zero means shuffled
lengths 0 through 21 except for `empty` and `empty_undo`, which
only call with zero lengths. The `copy` arm assembles the same
source instructions with LLVM. It checks the encoding. It gives
no independent evidence about the quality of the algorithm.
