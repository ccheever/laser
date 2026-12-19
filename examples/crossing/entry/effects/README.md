# Several effects at one instruction

A store can advance its cursor. An arithmetic instruction can set
the condition for several later instructions. The compiler checks
one instruction at the PC the author chose. [LLP 0049.017.013.010](../../../../llp/0049.017.013.010-instruction-effects.rfc.md)
records what this buys and what the proofs cover.

## Read the examples

Start with [Mark](mark.lsrk) and its [machine entry](mark.lsrm).
A tag with a set bit under the mask increments the corresponding
age and the running count. The input tags are read-only. Even
when two outputs use the same condition, only one test is needed.

```text
	one:
		ldr w7,[x0],#4
		ldr w8,[x2]
		ands w7,w7,w5
		cinc w8,w8,ne
		cinc w4,w4,ne
		str w8,[x2],#4
		subs w1,w1,#1
		b.ne one
```

Here `ands` sets the condition on the new word in `w7`. Each
`cinc` keeps that condition. The last `subs` sets a new one on
the remaining count. It also allows a borrow test on the incoming
count. No fact about the high half of any W input is needed.

* In paired and grouped value entries, use `adds`, `subs` and
  `ands` with W registers. The first two also allow an unshifted
  immediate from 0 through 4095. Use `eq` or `ne` with `b`,
  `csel`, `csinc`, `cinc` and `cset`. Read the predicate before
  a call or group boundary. A later writer always replaces it.
  Only a compare or subtract against an immediate supplies the
  unsigned threshold. Keep the first two length-test instructions
  together. Branches still pay for both paths.
* In a group, `[x2],#4` uses the old pointer and adds four bytes
  afterward. `[x2,#4]!` adds four before the access. `[x2,#4]`
  leaves the pointer alone. Use W and Q singles and pairs at
  word-aligned positions. The access must fit the guarded span.
  A cursor may finish one word position past its last element.
  A transfer may move backward within that span. Advance by the
  whole group before the next consuming iteration.
* Declare every changed X or V register and `nzcv`. A writeback
  needs its own base clobber. A store needs edit permission.
  Reject overlapping scalar writeback operands and duplicate
  load destinations. The [host obligations](../groups/README.md)
  include initialized disjoint views, exclusive edits and a
  separate result. Final value observation permits storing an
  unchanged word. It requires ordinary, unobserved memory.

Compare [the original Delta loop](../returns/flat.lsrm),
[arithmetic only](flags.lsrm), [addressing only](address.lsrm)
and [both](both.lsrm). All four implement [the same function](../frames/delta.lsrk).
[Mixed](mixed.lsrm) uses groups of 16, 8, 4 and 1 pairs.
[Independent assembly](expert.s) takes a different approach to
overlapping windows. See the [two briefs](author.md).

## Reproduce

Use the [Arm64 Darwin setup](../visit/README.md#reproduce) and
Python with `blake3`. From the repository root run

```sh
cargo build --offline -p laser-cli -p laser-ir -p laser-pilot
r=examples/crossing/entry/effects
python3 -B "$r/trial_effects.py"
python3 -B "$r/trial_effects.py" --controlled
python3 -B "$r/trial_effects.py" "$r/effect-times.csv"
python3 -B "$r/trial_effects.py" "$r/controlled/effect-times.csv"
```

Set `LASER_ENTRY_COMPILER` to pin a build. Pass `--link-only` to
stop after both linked runs. The first two commands print separate
scratch directories. The last two reanalyze recorded results and
need the calibration file beside each measurement file.

The K arm `k` is Both32. Other suffixes denote the switch to SIMD.
The second layout puts SIMD first and gives all eight crossed arms
the same constant setup. The `setup` control reverses that choice
for Both32 in each layout. `copy` assembles the same K instructions
with LLVM. `same` repeats the K function pointer and `repeat`
repeats the Rust pointer chosen on calibration. Width zero means
shuffled lengths 0 through 21, except for `empty` which only calls
with zero length. Only Delta is timed. Mark tests transfer to a new
author, algorithm and ownership pattern.
