# Change the loop schedule and keep the caller proof

[This experiment](../../../../llp/0049.012.008-logical-iterations.rfc.md)
uses the [unchanged tally](../extent/tally.lsrk) and the
[previously proved row predicate](../observations/words.lsrk).
The schedule applies only to the secondary value entry. It leaves
the source, ordinary ABI and unscheduled builds alone.

## Try the proof

Start with the [Arm64 toolchain](../README.md#run). Set absolute
paths for `LASER` and `LASER_LEAN_CHECK`. From this directory
run the following without an Ibex3 checkout.

```sh
work=$(mktemp -d)
mkdir "$work/old"
cat ../reference/empty/read.lsrk ../extent/tally.lsrk > "$work/read.lsrk"
cp ../observations/words.lsrk "$work/"
cat ../batch/read.lsrk ../extent/tally.lsrk > "$work/old/read.lsrk"
cp ../batch/words.lsrk "$work/old/"
(
  cd "$work" &&
  "$LASER" build read.lsrk --release --json --symbol-prefix partial_ \
    --prove-asm --asm-only words.joined --codegen-group read,words \
    --value-result read.tally,read.cleared,words.empty --value-calls \
    --require-loop-words read.value_tally=words.joined@35 \
    --unroll-loop read.tally=4+count --fixed-view read.cleared=4 \
    --model-reference old/read.lsrk \
    --require-model-reference-id 50b85f3ea7be57a1d49d9857640cffc0d91942ee43c027793f6f6639e8e0df3c \
    --emit-caller read.cleared,ref.read.cleared,read.tally,ref.read.tally \
    --require-model-eq read.cleared=ref.read.cleared,read.tally=ref.read.tally \
    --emit-abi partial --static-lib partial/lib.a
)
cat "$work/partial/caller.lean" ../reference/empty/Emitter.lean \
  ../extent/Consume.lean ../extent/Tally.lean Use.lean > "$work/Use.lean"
(cd ../../../../lean/LaserCheck && lean -j2 -DwarningAsError=true "$work/Use.lean")
```

`--unroll-loop read.tally=4` keeps the parameter updates in
source order. `4+count` requests independent wrapping sums.
Widths are 1, 2, 4 and 8. Width 1 has no separate tail and
cannot split. `@35` limits the static instruction count in
each returning cycle. For a single width-two remainder it
limits the contiguous tail through the return.

Inspect `partial/selection.json`. The `caller_model.schedule`
section names the actual Lean step and its checked equations.
`model_equalities` includes a `scheduled_rewrite` for the
scheduled root. [Use.lean](Use.lean) consumes the generated
equations. It checks the exact number of empty rows given enough
fuel and failure for every smaller budget. The count specification
and its proof come from the application. The compiler replays its
own equations during build. The last command independently checks
the application proof.

`native.loop_words` records the static packet and cycle locations.
Read `partial/read.value_tally.leaf.txt` to check which addresses
and accumulators the backend chose. This structural check leaves
native dataflow and the ABI outside the proof.

## Reproduce the measurements

Use the [previous study setup](../observations/README.md#reproduce)
through its `run.py build` step. It supplies the pinned bytecode,
original reference, portable K control and Rust libraries.
Use the same study directory here.

```sh
unset CARGO_TARGET_DIR
python3 -Bu run.py build "$work/study"
python3 -Bu run.py measure "$work/study"
python3 -Bu run.py results "$work/study"
```

Use `python3 -B run.py` alone to summarize [the saved trials](samples.csv).
The process checks 68 paired trials for each of four archive
orders, eight application and length combinations and 17 arms.
It rotates and reverses arm order, checks every vector, then
warms and times 64 scans per arm. The [bootstrap](../joint/summary.py)
resamples link orders and then paired processes within each order.
The four links rearrange K archives while the Rust controls stay fixed.

[The driver](driver.rs) separates the cost of a scan of existing
live vectors from their construction. [Matched Rust](matched.rs)
uses the same external status and slice ABI and four Arm64
instructions. `widen` uses [intrinsics](../observations/widen.rs).
`horizontal` is [inline NEON](../extent/neon.rs). `ship` applies
the original Rust emptiness test to the original storage.
The separate [allocation build](memory.txt) also compares the
entire emitted C text to shipping Rust. Only that build instruments
the four real predicate calls. The emitter never invokes the tally.
