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
  immediate store. Match every memory event in order. Inline
  helpers may take `out` data and `stores` bases.
* The 256 word and 256 statement limits still apply. Each of the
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
or `index` with an optional unsigned offset. One value broadcasts.
Use a bracketed list without spaces for individual lane values.
An unused high lane still needs a defined value.

* Declare clobbers with `v0` through `v7` or `v16` through `v31`.
  S, Q and V aliases share one physical register. Keep W and X
  operands within 0 through 15. Both sizes support register `sub`.
* Compute an address with `add x6,x0,w4,uxtw #2`. Use the address
  once with `ldr q3,[x6]` or `ldp q3,q6,[x6]`. Guard at least
  four or eight remaining words, respectively. The address cannot
  cross the loop header. The view needs ordinary, stable, little-endian
  word storage. A 16-byte alignment promise is unnecessary. Loads
  preserve source observation order. All writes remain scalar.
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

Each trial builds 25 archives and requires the exact entries in
the linked image. The driver replays the [closed two-call theorem](handoff.lean.in)
for each of four writers with fifteen Score schedules plus Signal.
The reader-specific controls use different inputs to distinguish
all four incorrect connections. The driver tests those miswirings,
word mutations and native cases and writes `measurements.csv`.
To summarize the three raw runs give `ratios.py` their measurement
paths with `--arm ramp --save /tmp/new-pairs.csv`. Use a fresh path.
With no `--save`, raw runs create `paired.csv` in the working directory.

The six reports cover successive experiments.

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

Lower ratios favor the numerator. Use `--arm four` for the reader
with the original rotated writer, `--arm stride` for Stride with
Weight. See [group results](../../../../llp/0049.017.012.000-ranked-entries.rfc.md#group-results)
for the Rust controls and scope.

The checked model assumes a valid aligned allocation, a live view,
exclusive mutation and separate output storage. It does not prove
the native caller, the loader, the K frontend or processor semantics.
Keep `runtime_binding_verified:false`. The native client includes a
deliberately wrong call that passes both individual byte demands.
