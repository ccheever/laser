# Select a counted Arm64 loop

[LLP 0049.017.012](../../../../llp/0049.017.012-composition-through-a-loop.research.md)
covers this experiment. Use the [entry prerequisites](../README.md)
on Apple silicon. From the repository root, with a fresh output directory, run

```sh
cargo build --offline -p laser-cli -p laser-pilot -p laser-ir
q=examples/crossing/entry/loops
target/debug/laser build "$q/integrate.lsrk" --release --prove-asm \
    --machine-entry "$q/rotated.lsrm" --emit-abi /tmp/positions \
    --static-lib /tmp/positions/lib.a --json
```

[Portable K](integrate.lsrk) reconstructs positions from second
differences. Compare the [direct writer](integrate.lsrm) with
[extracted helpers](extracted.lsrm) and the [rotated loop](rotated.lsrm).
The second schedule jumps to a bottom test before touching memory.
[Score](score.lsrk) reads the edited buffer with the writer's result
as its starting value. [Reload](reload.lsrk) observes an earlier edit
at the same index.

For two live views and real private procedure calls use the
[paired-loop rules](../visit/README.md#write-a-local-procedure).
The single-view form below supports additional schedules and inline
helpers.

## Map the state at one label

Write `iterate visit index w3 remaining w1 carry speed=w4,pos=w5`
after `clobber`. Omit `carry` if there are no live words. The label
must follow at least one instruction. Use distinct W registers in
w0 through w15. Keep the view base and output pointer in their
original X registers through every visit. The writer may reuse x0
for status at exit. Clobbers still apply.

* Use one `Slice[u32]` or `edit` view and optional input words.
  Before `for i in 0..<cells.len` use straight-line scalar bindings.
  After it return one scalar expression. No extra invariants,
  early exits or calls in the portable body.
* At the label expose every named scalar needed on the next trip
  or at exit, including unchanged inputs. To use the original
  length later, bind `let n=cells.len` before the range and carry
  `n`. The remaining count is private to the machine schedule.
* Start with zero index and full remaining length. Test that count
  with `cbz` or `cbnz` or the unsigned guard below. A path back to
  the label has to complete one or more source steps. Advance the
  index and decrease the count by that many. Return only after the
  last element, store the result exactly once and return zero status.
* Use `ldr wD,[xBase,wIndex,uxtw #2]` and the corresponding `str`
  only at the current index. Only the separate output uses an
  immediate scalar store. Match every memory event in order unless
  [independent edits](#read-ahead-in-one-edit-pass) are enabled. Inline
  helpers may take `out` data and `stores` bases.
* Allow [256 words per fragment](#count-between-headers) and 256
  source statements in total. Each of the
  machine and source walks has its own 1,024 step limit. Shared
  tails count for each path. Lean separately limits replay.
  `iterate` is a build declaration. The larger inspection language
  does not authorize it.

## Implement a decision without a data-dependent branch

Keep [score.lsrk](score.lsrk) unchanged. The [branch](score.lsrm)
skips the addition on zero. [Choose](choose.lsrm) replaces that
addition with an addition of zero. [Weight](weight.lsrm) computes
the contribution in another register before the comparison. Its
`align 64` keeps the 52-byte procedure within one aligned 64-byte
region. The linked demand checks the actual address.

```text
	inline fn weight(item:w,i:w,out term:w):
		clobber nzcv
		eor term,item,i
		cmp item,#0
		csel term,wzr,term,eq
```

Use an `out` register that can hold the term while `item` is still
live. The entry declares `nzcv` as well. [Total](total.lsrm) selects
between the old and new sums. In [hold](hold.lsrm) one condition
updates both the missing count and the last reading before a store.
For the same rule outside a loop see [match_key](match_key.lsrm).
The [assessment](../../../../llp/0049.017.012.000-ranked-entries.rfc.md#decision-results)
compares all three schedules.

## Take several steps before coming back

Keep one source loop. At the machine label specify how to recover
each live source word. For instance, [Four](four.lsrm) uses

```text
	iterate visit index w4 remaining w1 carry total=w2+%w5
```

Here the total is the wrapping sum of two independent registers.
Initialize both parts, preserve their sum after each group and
return the combined result. Each register belongs to just one
part of the mapping. The checker starts from any decomposition
of the sum on every visit.

A `cmp w1,#4` followed by `b.hs full` admits a group of four if
w1 holds the current remaining count. The other path has zero
through three items left. Test for zero there, process one if
nonempty and return to the label. [Pairs](pairs.lsrm) instead
finishes one odd item directly. [Two](two.lsrm) tests for zero
again between steps. [Split](split.lsrm) gives Pairs two partial
sums. The [writer](stride.lsrm) and its [bottom test](turn.lsrm)
each make two edits per full group. [Changes](changes.lsrk)
combines editing and [three partial sums](changes.lsrm).

* Use `b.lo` for the lower interval and `b.hs` for the upper.
  Declare `nzcv`. Use a fresh compare against 1 through 4095.
  The check uses the W value at comparison time. The branch
  consumes the comparison. Both intervals must be possible.
* Preserve the original view. Keep every read and write in order.
  A register calculation or selection can cross a load as long
  as the ordered access trace and result agree.
* The grouped proof has depth 256 and checks up to 256 nodes per
  expression before normalizing sums. The single-step proof remains
  available for direct carries.

## Schedule loads before pure choices

[Batch](batch.lsrm) loads four samples in order before calling
`weight`. [Lanes](lanes.lsrm) also uses four accumulators and
overwrites each sample between its compare and its select.
The comparison keeps the word it saw. Both select sources must be
defined before the destination is written. A second select may
reuse that comparison. Issue a new compare before `b.lo` or `b.hs`.

The compiler first tries to represent a select as a value.
At a K decision, matching carries can join. Both arms can also
store different values at the same sequence of indices before
reentry. See [Filters](filters.lsrk) and its [helper](filters.lsrm).
A read inside either arm stops this join. A physical branch still
costs both paths. If the value comparison fails, the compiler can
try splitting at each new selected condition when all duplicated
continuations fit the original 1,024 steps.

The predicate and both arms count toward expression size. For
large groups try forming each index from one fixed base instead
of repeatedly incrementing it. [These tests](group_tests.rs)
exercise both limits. The Lean preflight may reject before the
kernel decision. A successful selection still includes the
independently replayable kernel proof. The proof file and its
digest have changed even for old schedules.

## Carry vector registers through the loop

[Vector](vector.lsrm), [Eight](eight.lsrm), [Duo](duo.lsrm),
[Ramp](ramp.lsrm) and [Peeled](peeled.lsrm) all implement the same
[portable Score](score.lsrk). The smallest uses

```text
	iterate visit index w4 remaining w1 carry total=w2+%v0 keep v1=index+[0,1,2,3] v2=4
```

At `visit` the scalar `total` equals the wrapping sum of `w2`
and all four lanes of `v0`. Lane zero of `v1` equals `w4`. The
next three lanes equal `w4` plus 1, 2 and 3 modulo 2³². Each
lane of `v2` equals 4. The compiler checks these equalities at
entry and on every path back, including the scalar tail. A
`keep` item names a disjoint W or V register and a u32 constant
or `index` with an optional unsigned offset. A single W register
holding a carry is also a valid source. One value broadcasts.
Use a bracketed list without spaces for individual lane values.
An unused high lane still needs a defined value.

* Declare clobbers with `v0` through `v7` or `v16` through `v31`.
  S, Q and V aliases share one physical register. Keep W and X
  operands within 0 through 15. Both sizes support register `sub`.
* Compute an address with `add x6,x0,w4,uxtw #2`. Use the address
  with `ldr q3,[x6]` or `ldp q3,q6,[x6]`. Guard at least
  four or eight remaining words, respectively. The address cannot
  cross the loop header. The view needs ordinary, stable, little-endian
  word storage. A 16-byte alignment promise is unnecessary. Loads
  preserve source read order. For an edit, `str q3,[x6]` and
  `stp q3,q6,[x6]` use the same addressing and guard rules. A
  [retained base](retain.lsrm) still denotes the original index if
  you advance W4. A write to W6 or X6 kills it on that path. Each
  use checks the full span, including a paired store after one load.
  Every enclosing helper must declare `stores` on the original view.
* Use `movi` on `.4s` with an unsigned byte, `dup` from W,
  `mov` or `ins` into `.s[0]` through `.s[3]` of a defined vector,
  and `umov` back to W. Use `add`, `sub` and `cmeq` against zero
  on `.4s`. Use `and`, `orr`, `eor` and `bic` on `.16b`.
  `addv s0,v0.4s` sums the four words and clears the upper lanes.
  Read all sources before writing the destination.
* [Signal](signal.lsrk) has a [different helper](signal.lsrm).
  It subtracts a level from nonzero readings. [Peeled](peeled.lsrm)
  shows how to leave the loop after the last vector group without
  advancing every index register on each individual tail word.
  Each example uses the compiler's built-in proof rules.
* [Levels](levels.lsrk) uses a [single paired load](levels.lsrm) to
  drive two independent reductions. Its helper names the destinations
  `chanv` and `floodv`. Avoid condition names such as `lo` and `hi`
  for parameters. Run `cargo test -p laser-cli --test outcomes --
  quad_tests` for the standalone linked transfer and refusal cases.

## Give each label its own register layout

In [dispatch.lsrm](dispatch.lsrm) both labels implement the
same [score](score.lsrk) loop. Each names only the words it needs.

```
	iterate visit index w4 remaining w1 in 8.. carry total=w2+%v0+%v5 keep v1=index+[0,1,2,3] v2=4 v7=8
	iterate tail index w4 remaining w1 in 0..<8 carry total=w2
```

Place declarations together after `clobber`. Use `in lo..<hi`
for a half-open interval, `in lo..` through the last u32, or
omit the interval for all u32 counts. Every path into a label,
including fallthrough, must establish the interval, carried values
and `keep` facts from actual registers. Use the same local names
at every label. Their order and physical registers may change.
Only the original view, output pointer and declared words survive.
Flags, computed pointers and previous samples do not.

Within one visit consume one or more full source iterations,
return at zero, or go to a later declaration. A consuming edge
may go to any declaration. The textual order of instructions is
free. [Alternate](alternate.lsrm) changes registers around a
two-label cycle. Both schedules use one proof of the counted
source loop. Each implementation is still selected separately.
These are checked cuts inside one entry.

## Count between headers

[Sweep](sweep.lsrk) performs six scans. The [nine-wide body](sweep.lsrm)
has 286 instructions after expanding `step`. The [ten-wide version](deep.lsrm)
has 310. Select either with the command above using `sweep.lsrk` and a
fresh destination. Both pass the ordinary counted check.

Start at entry or an `iterate` header. Stop on return or arrival at
any header. Count at most 256 distinct instructions across **all**
branches from that start. Charge a suffix reachable from two starts
to both. Every visit including repeated visits costs one of the same
1,024 steps for the whole procedure. Splitting conditional values has
its own check. Each header still needs an induction argument. Adding
an ordinary label buys no space. For longer procedures the report
includes `fragments` (including entry), `peak_words` and `path_steps`.
The [caller experiment](../flow/README.md) measures the separate cost
of composing selected procedures.

## Hand the same view to another loop

[Traverse](traverse.lsrk) writes positions and then reads those
positions. It returns both the final position and a score. Its
[short scalar implementation](exchange.lsrm) exchanges the
*roles* of two registers without moving either value.

```text
	iterate write index w3 remaining w1 carry speed=w4,pos=w5
	iterate read range 2 index w1 remaining w3 carry pos=w5,total=w4
```

At the end of the first loop `w3` holds the original length and
`w1` holds zero. One `mov w4,w5` initializes the second loop's
total. The proof checks all three values even on empty input.
[Another version](traverse.lsrm) keeps the counters in their
original registers. [Pipeline](pipeline.lsrm) and [Cascade](cascade.lsrm)
use multiple labels and vector registers in the second pass.
[Calibrate](calibrate.lsrk) has [three passes](calibrate.lsrm).

* Number full source loops from one. The first number is optional.
  Put `range N` after the label name at every later loop header.
  The loop order comes from K. Each loop needs its own header
  and may have several. Use the same carried names at each
  header of a given loop. Keep their physical bindings explicit.
* Between loops use scalar bindings over the previous carried
  locals. Reach the next loop only after exhausting the current
  one. Establish its full initial frame before its first label.
  Do not reuse a sample, condition code or bound from an earlier
  loop. For a new smaller bound, guard the fresh remaining count.
  A label entered only at the start of the range can use index zero.
* Keep the same live view. Match reads and writes in order. A pass
  without source writes may only read, even under an edit loan.
  The shared instruction, statement and replay budgets still apply.
* Return one u32, or directly construct a public Copy record with
  two u32 fields at offsets 0 and 4, size 8 and alignment 4. Write
  each output field in offset order, then return success. Supply
  separate live output storage covering the whole result.
  Selection reports `ranges-u32-trace` with an explicit range
  number or an iterated record return.

Use the same prerequisites as below. This driver checks each
archive, the final linked words, two wrong implementations and
a copy with a changed reset. It runs Pilot, native and Rust
checks. Time the fresh clients separately after replay completes.

```sh
q=examples/crossing/entry/loops
for i in 0 3 7; do
    LASER_ENTRY_RANGES=1 LASER_ROTATE_LINK="$i" python3 "$q/trial.py" > "run$i.log" || exit 1
done
for i in 0 3 7; do
    "$(head -1 "run$i.log")/client" --time > "run$i.csv" || exit 1
done
python3 "$q/ratios.py" --arm cascade --save result.csv run0.csv run3.csv run7.csv
python3 "$q/ratios.py" --arm calibrate --recorded result.csv
```

See [the comparison](../../../../llp/0049.017.012.002-consumer.rfc.md#range-results)
and [recorded batches](ranges.csv). In the [client](sequences.rs)
`repeat` calls the same Cascade entry again. `two`, `dispatch` and
`stair` are pairs of calls. `abi`, `abi8` and `abi16` are optimized
Rust with the same record ABI. `ordered` uses volatile cells to
force scalar event order. `rust` and `inline16` allow inlining.
`fused` and `fused4` compute the same answer with a different trace.
For calibration `three` is ABI Rust, `inline3` allows inlining and
`fused3` combines the last two passes.

For the [follow-up table](tuned.csv), repeat the commands in a
fresh directory for outputs, with `LASER_ENTRY_RANGES=tuned` and
`--arm tuned` for calibration. The same client compares
[the revised calibration](tuned.lsrm) against the scalar version
and adds two Rust functions built as a separate object. `external16`
uses the same implementation as `abi16` and `external3` uses the
same implementation as `three`. Separate compilation keeps the
caller from seeing the success status in advance. Use the same
compiler build and target for both objects. Run each client only
after the driver has completed successfully.

## Read ahead in one edit pass

[Brighten](brighten.lsrk) adds a bias to each cell. Its
[machine entry](brighten.lsrm) reads four cells together,
edits them and calls a helper to store them. In order to read
cell one before storing cell zero, the author writes
`commute cells range 1` just after the clobber list. The export
build must independently agree, including when checking the final
linked image.

```sh
laser build "$q/brighten.lsrk" --release --prove-asm \
    --machine-entry "$q/brighten.lsrm" --commute-edits cells:1 \
    --emit-abi bright --static-lib bright/lib.a --json
```

Use this only with ordinary initialized memory under a single
exclusive loan. The whole call requires no faults, external
observers, volatile effects or overlap with the separate output.
The generated ABI symbol includes `commute1_cells_` for this
selection. Regenerate both bindings and libraries. Avoid manually
reproducing that prefix. A read may move before a write to a **different** cell within
the named pass. Both reads and writes keep their own order,
values and count. Each cell keeps its complete history. Jumps,
decisions and headers stop exchanges. The selected theorem
covers modeled execution. The linked check compares words in
the supplied file. It cannot establish that a running caller
meets these requirements.

`keep v0=w2` says every lane holds the value carried in `w2`.
Use `dup` once before entry. Prove the equality on every incoming
edge by preserving or rebuilding it. The actual lanes still cross
the header. The [negative tests](edit_tests.rs) include a modified
lane, an omitted permission, a stale address and an intervening jump.

[Calibration](calibrate.lsrk) selects only the second of three
passes. Compare [scalar read-ahead](queued.lsrm), [eight cells](packed.lsrm)
[sixteen cells](stream.lsrm) and [a four-cell tail](quarter.lsrm)
to [ordered scalar edits](tuned.lsrm)
between identical vector reductions. Run on Darwin Arm64 with the same
prerequisites as the development trial. Keep the measurements separate
from concurrent builds.

```sh
for i in 0 2 4; do
    LASER_ENTRY_RANGES=edits LASER_ROTATE_LINK="$i" LASER_RUST_SLOT=$((i+i/2)) \
        python3 "$q/trial.py" > "edit$i.log" || exit 1
done
for i in 0 2 4; do
    "$(head -1 "edit$i.log")/client" --time > "edit$i.csv" || exit 1
done
python3 "$q/ratios.py" --arm stream --save results.csv edit0.csv edit2.csv edit4.csv
```

See [the paired measurements](edits.csv) and [assessment](../../../../llp/0049.017.012.002-consumer.rfc.md#measurements-of-independent-edits).

## Repeat the development trial

Use Python 3 with `blake3` for the standalone experiment.
Set `LASER_ENTRY_COMPILER` to replay a frozen executable.
The driver prints its output directory first.

```sh
python3 "$q/trial.py"
LASER_ROTATE_LINK=5 python3 "$q/trial.py"
LASER_ROTATE_LINK=11 python3 "$q/trial.py"
python3 "$q/ratios.py"
python3 "$q/ratios.py" --recorded "$q/decisions.csv" --arm weight
python3 "$q/ratios.py" --recorded "$q/groups.csv" --arm both
python3 "$q/ratios.py" --recorded "$q/turn.csv" --arm turn
python3 "$q/ratios.py" --recorded "$q/values.csv" --arm early
python3 "$q/ratios.py" --recorded "$q/simd.csv" --arm ramp
python3 "$q/ratios.py" --recorded "$q/edges.csv" --arm peeled
```

Set `LASER_ENTRY_BLOCKS=1` on each of the three trials to
measure independently checked labels. To isolate timing from
compilation, run each resulting client again with that setting
and redirect stdout to a separate file. Then run

```sh
python3 "$q/ratios.py" --arm dispatch --save /tmp/labels.csv run{0,5,11}.csv
python3 "$q/ratios.py" --arm stair --recorded "$q/labels.csv"
```

Each trial builds 29 archives and requires the exact entries in
the linked image. The driver replays the [closed two-call theorem](handoff.lean.in)
for each of five writers with seventeen Score schedules plus Signal.
[Tones](tones.lsrm) is a separate graphics transfer, with its
own portable [source](tones.lsrk) and independent Rust results.
The reader-specific controls use different inputs to distinguish
all four incorrect connections. The driver tests those miswirings,
word mutations and native cases and writes `measurements.csv`.
To summarize the three raw runs give `ratios.py` their measurement
paths with `--arm ramp --save /tmp/new-pairs.csv`. Use a fresh path.
With no `--save`, raw runs create `paired.csv` in the working directory.

The reports cover successive experiments.

* `paired.csv` records the two original branch runs.
* `decisions.csv` has two runs each with the first client, expanded
  checks and 64-byte alignment for Weight. Odd runs reverse archive
  order, even runs link in declaration order.
* `groups.csv` pairs Stride and Four as `both`. It rotates arm
  order between rounds.
* `turn.csv` adds Turn with Four as `turn` and balances execution
  slots using shuffled permutations.
* `values.csv` adds the `batch` and `lanes` readers and Stride
  with Batch as `early`. The last four tables rotate the archive
  list by 0, 5 and 11 places for runs 0, 1 and 2. In the `values.csv`
  experiment 21 timed rounds cover 21 of the 22 chain slots per arm.
  See [the assessment](../../../../llp/0049.017.012.000-ranked-entries.rfc.md#choice-results).
* `simd.csv` adds five vector schedules, explicit Rust intrinsics
  at eight and sixteen words per group and `same` for the K Stride
  writer with the Rust iterator reader. The three links use the same
  rotations. Each arm gets 21 of 30 chain slots per link. To repeat
  the additional size checks, run a built client with
  `LASER_ENTRY_EDGES=1` and redirect stdout to a fresh CSV. Use
  `ratios.py` with `--save` for the table in `edges.csv`.

* `labels.csv` records direct calls from [the timing loop](blocks.rs).
  Zero in the length column denotes shuffled lengths from zero
  through sixteen. `dispatch` and [`stair`](stair.lsrm) use
  Stride for the writer. `alternate` uses Alternate with Dispatch.
  `same`, `intrinsic` and `intrinsic16` use Stride with Rust
  readers. `inline8` and `inline16` let the compiler inline the
  reader. The latter has an eight-word remainder before its
  scalar tail. `rust` allows both passes to inline. `fused`
  and `fused4` remove the second pass, changing the memory
  events. `fused4` uses two four-lane prefix sums per tile. See the [label comparison](../../../../llp/0049.017.012.000-ranked-entries.rfc.md#label-results).

Lower ratios favor the numerator. Use `--arm four` for the reader
with the original rotated writer, `--arm stride` for Stride with
Weight. See [group results](../../../../llp/0049.017.012.000-ranked-entries.rfc.md#group-results)
for the Rust controls and scope.

The checked model assumes a valid aligned allocation, a live view,
exclusive mutation and separate output storage. It does not prove
the native caller, the loader, the K frontend or processor semantics.
Keep `runtime_binding_verified:false`. The native client includes a
deliberately wrong call that passes both individual byte demands.
