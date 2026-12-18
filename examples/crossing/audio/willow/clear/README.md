# A write through nested loops and paired stores

[LLP 0049.019.004](../../../../../llp/0049.019.004-block-facts.rfc.md#carry-a-nested-edit-to-paired-stores)
records the design, review and limits. The two program sources are
[Willow's original clear](../history.lsrk) and [the Arm64 procedure](clear.lsrm).
The latter binds physical registers to K names, computes four offsets
in a `comptime for`, and reuses the zero left by the length check.
[Search](../../../line/whole/hit-blocks.lsrm) uses the same machinery
for a descending label family and symbolic dispatch.

## Replay the proof

Run from the repository root on Darwin Arm64. Set `LASER_LEAN_CHECK`
to the built checker, and put Clang, llvm-mc and the pinned Lean on PATH.
Check for two passing tests and no skipped prerequisites.

```sh
cargo test --offline -p laser-cli --test outcomes paired_willow -- --nocapture
cargo test --offline -p laser-cli --test outcomes overwrite_and_break -- --nocapture
```

The [test](tests.rs) compares every word with the independently
assembled [literal control](control.S) in a linked image. It passes
the linked query's `--proof-input --with-source` to Lean. The
[portable proof](ClearSource.lean) follows the original loops,
including the guard on `top` and the captured outer bound. The
[machine proof](ClearMachine.lean) starts from the fetched words,
carries the zero in w3 across the back edge and checks `ret`. Both
reach the same list of word writes, result and replayed memory.
[Checks](Checks.lean) include an asymmetric vector pair followed by
a load, since eight zero lanes could conceal a lane-order mistake.
Negative tests never run the modified procedures.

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
```

[compare.py](compare.py) transports the inspector's exact words
through a temporary object, checks the linked interval before each
execution, and runs [Willow's client](../test.c) five times, changing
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
