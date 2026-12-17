# Move work across a module and reuse the result proof

The [original paired count](../lanes/lanes.lsrk) counts bits in
Ibex3 liveness sets. Its [independent proof](../folds/Folds.lean)
covers the exact mathematical answer. Two [new callers](read.lsrk)
test different ways to move the work.

* `by_batch` calls [a separate loop](reduce.lsrk) that returns a
  scalar. `batch` sums the byte counters modulo 256 per byte over
  complete eight-word blocks, then widens and sums. It ignores any
  incomplete block. Only the enclosing [count](variants.lsrk)
  supplies the 120-word cap and handles the optional four-word tail.
  A direct call on 128 all-ones words would wrap every byte to zero.
* `by_record` keeps the loop and imports a single step returning
  `Lanes4`. Its four fields are the new state. The original and
  extracted steps use the same schedule and public slice rules.

## Replay the proofs

Use the [parent setup](../README.md#run) on Darwin Arm64 with
absolute paths for `LASER` and `LASER_LEAN_CHECK`. From this
directory stage the original sibling and the three new modules
together. The example uses the same module order as the tests.

```sh
work=$(mktemp -d)
cp ../lanes/lanes.lsrk read.lsrk variants.lsrk reduce.lsrk "$work/"
"$LASER" build "$work/read.lsrk" --release --prove-asm \
  --value-result read.run,lanes.delayed,read.pair,lanes.paired,read.by_batch,read.by_record,variants.count_batch,variants.count_record,reduce.batch,reduce.widen \
  --value-calls --codegen-group lanes,read,reduce,variants --symbol-prefix carry_ \
  --emit-caller read.pair,lanes.checksum,read.run,read.by_batch,read.by_record \
  --require-model-eq read.by_batch=read.pair,read.by_record=read.pair \
  --require-loop-words read.value_by_record=reduce.duo@34 \
  --emit-abi "$work/out" --static-lib "$work/out/lib.a" --json
{
  cat "$work/out/caller.lean"
  echo 'open Laser.Machine.P0'
  cat ../lanes/Carry.lean ../folds/Folds.lean Compare.lean
} > "$work/Proof.lean"
(cd ../../../../lean/LaserCheck && lean -DwarningAsError=true "$work/Proof.lean")
```

The compiler checks the selected blocks, then replays the combined
`caller.lean` before publishing. Look up entry numbers by qualified
name in `caller_model.roots`. Slots refer to `caller_model.bindings`
when there are several providers. Numbers are local to this build.
A comparison may use only distinct public roots with matching
positional inputs and a common scalar result. The command accepts
one comma-separated list of comparisons.

`model_eq0` and `model_eq1` compare the selected callers for every
input and mathematical bound, including failed preconditions.
Every nested loop invocation starts with that same bound. Failure
maps to `none`, so error identities and the order of failures are
outside the claim. Failed proof search stops the build and cannot
establish that two functions differ.

An equality can hold when both functions always fail.
[Compare.lean](Compare.lean) is the separate success check. It
rewrites the two new roots to the old one and applies `exact_counts`
to all lengths below 2³² divisible by four, with bound `length+1`.
It also checks the producer and consumer in order, before summing,
and exercises the minimum bounds for five concrete lengths. Only
the compiler's closed equations run during a build. The author
runs the final proof separately.

The translator to the Lean model, native lowering, ABI and final
executable remain trusted. The object demand applies to the selected
returning component on this toolchain. The entire function is larger.

## Repeat the Ibex3 measurements

Use the [same offline dependencies and Ibex3 tree](../batch/README.md#reproduce-the-study)
at `3b2d0647`. Set `IBEX3` to its absolute path. Run from here
with a new directory.

```sh
unset CARGO_TARGET_DIR
python3 -Bu experiment.py "$work/study" > "$work/log" 2>&1
python3 -B ../lanes/results.py "$work/study/samples.csv"
python3 -B ../lanes/results.py samples.csv
```

[The experiment](experiment.py) replaces the two out-of-line
controls of the [paired trial](../lanes/README.md#repeat-the-measurement)
with the two extractions. It checks every word of the three complete
functions against [pair](pair.words), [by_batch](by_batch.words) and
[by_record](by_record.words) in the archive and four linked executables.
Those are toolchain-specific observations. The Rust oracle also checks
shifted slices, single bits, wrapping seeds, short inputs and actual
liveness vectors. See the [raw times](samples.csv), [memory counters](memory.txt)
and [assessment](../../../../llp/0049.012.003-separate-providers.rfc.md#assessment).

The script also repeats both automatic comparisons after renaming the
original provider, moving the new definitions first and reordering the
requested roots. The separate functional proof still uses the original
ordering. Finally it stages two deliberately incorrect callers.
[Failures.lean](Failures.lean) demonstrates their different answers on
one set bit and a 124-word input. The compiler regression suite tests
that demanding either equality prevents publication.
