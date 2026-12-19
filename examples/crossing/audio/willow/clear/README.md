# A write through nested loops and paired stores

[LLP 0049.019.004](../../../../../llp/0049.019.004-block-facts.rfc.md#carry-a-nested-edit-to-paired-stores)
records the design, review and limits. The two program sources are
[Willow's original clear](../history.lsrk) and [the Arm64 procedure](clear.lsrm).
The latter binds physical registers to K names, computes four offsets
in a `comptime for`, and reuses the zero left by the length check.
[Search](../../../line/whole/hit-blocks.lsrm) uses the same machinery
for a descending label family and symbolic dispatch.

[Four schedules](../../../../../llp/0049.019.004-block-facts.rfc.md#carry-a-proof-across-schedules)
use the same proof. Each row names one authored K file. The result
and vector registers are free choices within this experiment.

| Code | Bytes | Words per trip | Registers | When history advances |
|---|---:|---:|---|---|
| [tile](clear.lsrm) | 76 | 32 | w3, v0 | After four stores |
| [split](paths/split.lsrm) | 72 | 16 | w7, v5 | Between two stores |
| [ahead](paths/ahead.lsrm) | 76 | 32 | w15, v17 | Before four stores |
| [single](paths/single.lsrm) | 64 | 8 | w4, v2 | Before one store |

## Replay the proof

Run from the repository root on Darwin Arm64. Set `LASER_LEAN_CHECK`
to the built checker, and put Clang, llvm-mc and the pinned Lean on PATH.
Expect three Willow tests and one test for each remaining filter. Check
for skipped prerequisites even when the process succeeds.

```sh
cargo test --offline -p laser-cli --test outcomes paired_willow -- --nocapture
cargo test --offline -p laser-cli --test outcomes overwrite_and_break -- --nocapture
cargo test --offline -p laser-cli --test outcomes direct_scalar_entry -- --nocapture
```

The [test](tests.rs) compares every word with the independently
assembled [literal control](control.S) for tile and its counterparts in
[paths](paths/) for the other schedules. It passes
the linked query's `--proof-input --with-source` to Lean. The
[portable proof](ClearSource.lean) follows the original loops,
including the guard on `top` and the captured outer bound. The
[machine proof](ClearMachine.lean) starts from the fetched words,
carries the zero in the selected register across the back edge and
checks `ret`. [Path](../../../entry/Path.lean) follows the words up to
a proposed loop header or a return. [Rank](../../../entry/Rank.lean)
requires a strictly smaller remaining length on every revisit and
connects the segments in execution order.
The iteration no longer promises that the fill vector remains
zero. [Live](../../../entry/Live.lean) supplies that fact in
`closed` by checking every control edge after initialization. Each
subsequent pass uses it for the actual paired stores. The same
rule carries a [nonuniform lookup mask](../../../line/whole/proof/Mask.lean)
through the text layout loop. Both Willow proofs reach the same
list of word writes, result and replayed memory.
[Checks](Checks.lean) include an asymmetric vector pair followed by
a load, since eight zero lanes could conceal a lane-order mistake.
[Negative tests](Negative.lean) include a load that observes the wrong
value despite identical writes. [Counterexamples](Counter.lean) check
concrete inputs for five procedures with matching K and assembly that
disagree with the specification. Negative tests never execute altered
native code. [Clamp](../../../entry/Clamp.lean) uses the same path
rules for a separate scalar computation.

The caller owes the ABI loan and valid memory mappings. This is a
sequential little-endian model for normal memory supporting these
accesses at four-byte alignment. It excludes faults, concurrency,
atomicity and the implementation of return to the caller. Rejecting
a length executes no history store. The ABI result slot is always
written and must remain distinct from any live slice even on rejection.
The checker for normal builds does not select this procedure.

## Run the comparison

From this directory, supply a Laser executable and a fresh CSV path.

```sh
python3 compare.py "$LASER" /tmp/willow-clear.csv
python3 compare.py "$LASER" /tmp/willow-reversed.csv --reverse
```

[compare.py](compare.py) transports the inspector's exact words
through a temporary object, checks the linked interval before each
execution, and runs [Willow's client](../test.c) ten times, changing
only `clear`. No external script generates K instructions. The
[paired client](compare.c) checks all 2,048 valid lengths and nine
invalid ones for each entry, with sentinel words and four buffer
offsets. Timing uses a single indirect call site. The integrated group
adds the same native Willow 32-word push and one peek. These are
experimental controls. There is no shipping Rust counterpart in this
trial.

[observed] Apple M5 Ultra, Clang 22.1.8, Rust 1.97.0, Lean 4.36.0.
Frozen Laser executable SHA-256
`11ba63dadac711bd96f0585d911df3ab3601ab09559b21b0e57b06afebf3f253`.

[Round one](paths/round1.csv) starts aligned to 64 bytes.
[Round two](paths/round2.csv) starts four bytes past alignment.
Each uses eight warmups and 32 paired rounds per group, rotating
and reversing entry order. Each entry clears 4,194,304 words per
round on warm buffers. Times are ns per call or integrated group.

```sh
python3 -c 'import compare; compare.summarize(open("paths/round1.csv"))'
python3 -c 'import compare; compare.summarize(open("paths/round2.csv"), "ahead")'
```

Read the comparison columns in CSV order, omitting the chosen
subject. Positive means the subject took longer. Brackets give
the 10th and 23rd ordered paired percentage differences. Each
K machine body has no calls or stack operations and uses the
same storage as tile.

## Independent rearrangement

The [author](route/notes.md) received the frozen K executable, the
original portable definition and the original tile body.
[The rearrangement](route/trial.lsrm) changes the test order,
branch direction and location of the error block.
[Change](route/Change.lean) reuses the original placement envelope
for a same-size replacement. The test binds all three schedules
to independently assembled words and proves a disagreement at
65,536 words for [the boundary change](route/wrong.lsrm). Never
execute the wrong variant. The proof uses the same source and
frame throughout. [The report](../../../../../llp/0049.017.010.003-shared-operations.rfc.md#moving-machine-control-flow)
describes the trust assumptions.

At `6b7044b29` the driver added `route` as the ninth entry. It measured
nine warmups followed by 36 rounds in each group. To replay from
this directory with the frozen Laser executable on Darwin Arm64,
use fresh paths for the two output files.

```sh
python3 -B compare.py "$LASER" /tmp/clear-forward.csv
python3 -B compare.py "$LASER" /tmp/clear-reverse.csv --reverse
python3 -B -c 'import compare; compare.summarize(open("route/forward.csv"), "route")'
```

The [forward](route/forward.csv) and [reverse](route/reverse.csv)
runs differ in buffer offset order. The last column holds the new
schedule. For these samples brackets in the summary contain the
10th to 27th paired differences in ascending order.

## Changing scalar and SIMD registers together

The tenth [entry](values/trial.lsrm) uses x9 and v4 and issues
the subtract before the four paired stores. The [author](values/notes.md)
worked with frozen Laser. [Reorder](values/Reorder.lean) checks
the new register contract and proves that the old one refuses it.
The [stride counterexample](values/wrong.lsrm) fails the loop
condition on reentry. Both versions report success for 64 words.
The second tile starts at a different byte. Only run this comparison
in Lean. The test and the benchmark both require the same
[portable body, register declaration and words](values/input.txt).

[Forward](values/forward.csv) and [reverse](values/reverse.csv)
record 10 warmups followed by 40 measured rounds per group. The
driver reports `values` by default. For these runs brackets
give the middle 95% of 5,000 bootstrap medians of paired percentage
differences within each group, seed 179. Replay from this directory.

```sh
python3 -B -c 'import compare; compare.summarize(open("values/forward.csv"), "values")'
python3 -B -c 'import compare; compare.summarize(open("values/reverse.csv"), "values")'
```

See [the assessment](../../../../../llp/0049.017.010.003-shared-operations.rfc.md#following-values-across-register-choices)
for the frozen executable, caller assumptions and results.

## Earlier five-entry trial

[First run](varied.csv) measures a 64-byte-aligned history then one
shifted by four bytes. [Second run](opposite.csv) reverses the two
`series` calls in `compare.c`. Both use five warmups per group, 30
paired rounds with rotating and reversing order, repeated warm
buffers and 4,194,304 words cleared per entry per round. Offsets
are in words. Times are ns per call or group. Read a saved run with

```sh
python3 -c 'import compare; compare.summarize(open("varied.csv"))'
```

Columns are offset, integrated flag, length, median K time and four
paired median percentage differences in order against native Willow,
[Rust fill and tuned Rust](../../rust/history.rs), then
[Rust inline assembly](../../rust/local.rs). Positive means K took
longer. Brackets give the 10th and 21st ordered differences of 30.
These are descriptive intervals. Time drift, cache state and shared
host load limit inference. [Initial](pairs.csv) and [repeat](repeat.csv)
measurements used only the aligned array before the offset parameter
was added. Keep them separate from the two-placement comparison.

The linked K interval is 76 bytes with no calls or stack operations.
Each implementation takes the same caller-owned 4n bytes and a
separate four-byte output slot. The machine procedure requires no
other storage. The initial and reverse-order linked comparisons
showed both Rust source controls calling `_bzero` under `otool -tvV`.
Their call paths use a 32-byte caller frame. The library's internal
work and memory use were not measured.
