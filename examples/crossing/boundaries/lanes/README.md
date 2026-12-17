# Keep the byte counts in registers

[The example](lanes.lsrk) consumes groups of four u64 words.
One group is one 256-bit Ibex3 register set. The storage stays
borrowed. [The imported caller](read.lsrk) can ask for either
of two schedules. Both have the same precondition and result.

* `run` keeps two sets of 16 byte counters, adding at most
  eight to each byte on every step. It flushes after 31 rows.
* `pair` makes one view of the even prefix. It handles two
  rows at once, 15 times at most, then flushes both vectors
  together. A final odd row starts from zero.

For example, the first word of the two-row update is
`u8x8_add_wrap(a,u8x8_add_wrap(u8x8_popcnt(w),u8x8_popcnt(e)))`.
The first operation counts each byte of `w`, and likewise
for `e`. Byte zero is always the low eight bits of the word.
Each addition wraps inside its own byte. `u8x8_sum` widens
before summing, so all eight bytes set to 255 give 2040.
The portable expressions work without assembly. The
`checksum` example intentionally allows wrap.

## Try the pair

Use the [parent setup](../README.md#run) with absolute paths
for `LASER` and `LASER_LEAN_CHECK`. On Darwin Arm64, from
this directory, run

```sh
work=$(mktemp -d)
"$LASER" build read.lsrk --release --prove-asm \
  --asm-only lanes.split,lanes.finish,lanes.mix,lanes.duo,lanes.both \
  --codegen-group lanes,read --symbol-prefix carry_ \
  --value-result read.run,lanes.delayed,read.pair,lanes.paired --value-calls \
  --require-loop-words read.value_pair=lanes.duo@34 \
  --emit-abi "$work/out" --static-lib "$work/out/lib.a" --json
cat "$work/out/read.value_pair.leaf.txt"
cat "$work/out/lanes.selection.lean" Carry.lean > "$work/batch.lean"
(cd ../../../../lean/LaserCheck && lean "$work/batch.lean")
```

The object demand counts the whole returning component,
including the outer loop. Look for the 14-instruction inner
cycle from the first paired load through the backward
conditional branch. The two accumulators stay in v0 and v1
on that edge. The one-row version moves v1 to v0 once per
flush. The paired version removes that move too.

[Carry.lean](Carry.lean) checks the actual portable packets,
the forward accumulation bound, resetting batches, the final
odd row and a bound on the total. A caller must show that
the lists correspond to its partition of the input. The K
loop, compiler, ABI and final executable remain outside the
machine equivalence theorem. The script checks a particular
linked schedule separately. [Caller equations](../folds/README.md)
now cover that partition and both loops in the typed IR model.
Other toolchains may produce
correct but different instructions and fail this comparison.

## Repeat the measurement

Set `IBEX3` to the same Ibex3 tree at `3b2d0647` used by the
[batch study](../batch/README.md#reproduce-the-study). Its
builder checks source digests and builds scratch variants.
Use a new output directory and the same offline dependencies.

```sh
unset CARGO_TARGET_DIR
python3 -Bu bench.py "$work/study" > "$work/observations.txt" 2>&1
python3 -B results.py "$work/study/samples.csv"
python3 -B results.py
```

[The driver](trial.rs) uses the previous study's timer and
producer. `carry` and `paired` are K's two new schedules.
`fast` and `wide` are the previous one- and two-row K
consumers, each flushing on every iteration. `split` and
`pair30` are [matching inline Rust](controls.rs). `out_split`
and `out_pair` use those same functions compiled in a
[separate object](boundary.rs) behind the generated slice and
status wrapper. `four` splits across four accumulators.
`widen` uses pairwise widening additions and 4095-row batches.
`neon`, `delay` and `dual` are the previous Rust schedules.
`ship` uses the original Cargo build's register-set method
and `layout` the transparent-layout version. `safe` sums
ordinary word counts. Fresh analysis replaces `safe` with
`control`, the unchanged source in the scratch build.

Time consumption on the original `vectors` first. `pool`
uses a contiguous scratch copy made before timing. `fresh`
repeats header verification and analysis, then consumes both
live vectors for each function. The sum is a study consumer.
Ibex3 emission normally asks whether the sets are empty.
This experiment makes no change to the production emitter.

[The builder](bench.py) checks every linked word before
measurement and tries six altered listings for each function
in each order. See [the observations](samples.csv) and
[the assessment](../../../../llp/0049.012-vector-state.research.md#results).
A separate instrumented run records Rust allocator calls and
incremental peak requested bytes in `memory.txt`. It cannot
detect arbitrary foreign allocations. Each K helper also
requires `no_alloc`.

[The preliminary run](initial.csv) used the first twelve arms
with 36 processes per link. The [first paired run](busy.csv)
and [repeat](samples.csv) use 32 per link and add `paired`,
`pair30` and both separate Rust objects. The repeat also
checks fresh arbitrary seeds, all-255 seeds and the two
branches that reject short views before the loads. The
[allocator observations](memory.txt) are from that repeat.
Pass any of the CSV paths to `results.py` to see paired
intervals and the range of link medians.

## Try folding the odd row into the last group

Run the following once after `bench.py`, using the same
scratch directory. The [additional experiment](tails.py)
substitutes a [new loop](fold.lsrk.in) into a scratch copy
of the provider. It also tries moving the conditional odd
row before the pairs. The selected blocks have unchanged
meaning. [Rust](tails.rs) uses the same two orders.
`short` and `long` divide vectors at 31 rows inclusive for
`short`. The odd and even categories divide those same
vectors by parity. These groups overlap the length groups.

```sh
python3 -Bu tails.py "$work/study"
python3 -B results.py "$work/study/tails/times.csv"
python3 -B results.py tails.csv
```

[These additional timings](tails.csv) compare six schedules
on borrowed vectors. They exclude the work to group the
slices. They describe a different host program from the main
comparison. In particular the placement of the linked Rust
code differs.
