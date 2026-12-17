# A different reduction inside the same Ibex3 loop

Can the implementation author change how the four words of a
live register set are combined without editing any client proof?
[LLP 0049.012.006](../../../../llp/0049.012.006-equivalent-reductions.rfc.md)
records the design, controls and decision.

| Build | K expression | Selected instructions | Additional equality |
| --- | --- | --- | --- |
| `whole` | adjacent pairs | scalar pairs | none |
| `simd` | adjacent pairs | vector pairs across lanes | machine result |
| `reduced` | crossed pairs | same vector instructions | one portable call shared by both roots |

The [SIMD function](words.lsrk) operates on a single borrowed
four-word prefix. The [driver](run.py) generates the other grouping,
pins the [old program](../batch/words.lsrk) with the same
[counting loop](../extent/tally.lsrk) appended, and requires
`read.cleared` and `read.tally` to agree with their reference entries
for every input and loop budget. This includes equal failure.
No matching heuristic gets to waive those checks.

## Reproduce

Use Darwin Arm64 and the [extent setup](../extent/README.md#reproduce-both-measurements)
through `extent.py`, including the pinned Ibex3 source, Rust, LLVM
and Lean settings. From this directory use the same study directory.

```sh
unset CARGO_TARGET_DIR
python3 -Bu run.py build "$work/study"
python3 -Bu run.py measure "$work/study"
```

The build separately replays the same [reference predicate](../reference/empty/Emitter.lean),
[borrow and four decisions](../extent/Consume.lean) and
[loop invariant and count](../extent/Tally.lean) for each implementation.
For a list of rows shorter than 2³² words and a loop budget strictly
larger than the number of rows, the modeled result is a success
containing the number of empty rows. These application theorems
remain authored Lean. The compiler generates and checks the machine
and caller equalities used in their replay.

The measurement checks every linked tally against its object,
requires the two SIMD implementations to have identical code and
checks that the code moves between link orders. The loop demand
itself checks a structural cycle in the object. Neither check proves
the ABI, execution of that cycle, the C translation, or the behavior
of the surrounding native Rust program.

The [vector driver](../extent/vectors.rs) compares every original
live-in and live-after vector with shipping Rust before timing.
It also checks empty inputs, partial rows, lengths through 12 and
512 single-bit perturbations. Each timed scan starts with the live
vectors already built. The twelve arms include portable K, fixed
single-row K, a [matched Rust slice ABI](../extent/flat.rs),
[independently scheduled Rust](../extent/neon.rs), and the shipping
emptiness test on its own representation. The paired timer rotates
and reverses arm order. One run uses 48 processes per link order
and 64 repeated scans per arm. The reported ratio is the median of
four within-link medians. Intervals resample links and processes.

Run `python3 -B run.py` to summarize the [paired samples](samples.csv).
The [allocation counters](memory.txt) apply to the scans only.

## What if the values differ?

The build also checks a [proof-only alternative](Observe.lean).
It replaces two lane extracts and an OR with a byte maximum
and a single extract. LLVM MC checks the instruction encodings.
For four copies of 256 the raw result changes from 256 to 1.
The caller tests only for zero. That observation agrees on every
input, and the generated predicate and whole loop still have
identical optional results. The proof uses a separate dispatch
on this one-block graph. No alternative block is emitted or timed.
Replay just this check after building with

```sh
python3 -Bu run.py observe "$work/study"
```
