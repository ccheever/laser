# Borrow two parts of one allocation

Read the [decision and limits](../../../llp/0049.001-split-loans.rfc.md#decision).
Use the [crossing setup](../README.md#replay) on Darwin Arm64.
Run from `examples/crossing` with `LASER` and `LASER_LEAN_CHECK` set.
The host was an Apple M5 Ultra on macOS 27.2.1 with Python 3.9.6,
Clang 22.1.8, Rust 1.99.1 and the repository Lean toolchain.

```sh
python3 -B splits/compare.py --pairs 21 > "$work/pair.csv"
python3 -B splits/compare.py --summary "$work/pair.csv"
python3 -B splits/compare.py --cases "$work/all765" --pairs 21 > "$work/packed.csv"
python3 -B replay.py --summary "$work/packed.csv"
```

Omit `--pairs` to skip measurement. [compare.py](compare.py) assembles
each K source in a temporary directory. [clipped.lsrk](clipped.lsrk)
uses the helper in [paired.lsrk](../paired.lsrk).
[joined.lsrk](joined.lsrk) uses [carry.lsrk](../../ibex3/bytecode/carry.lsrk).
To see the original partition trial with K enabled, run
`python3 -B replay.py --revised spec open` from [starts](../../starts).

## Two editable views

[The Rust oracle](oracle.rs) uses safe `split_at_mut` and a zipped loop.
It emits 9,100 cases. Replay the ordinary K caller with
[pair.lsrm](pair.lsrm) and the shorter caller with
[clipped.lsrm](clipped.lsrm). The script checks the suggested
operands, call destination and both stores. Each run requests the
corresponding linked direct site with `test-region --exact-body`.
Exchange x9 and x12, then require a placement collision to fail.
Compare the whole input and output, including partial completion.
These bodies are test-only. The selected private call is exercised
in hardware. The visit count comes from Pilot.
See the [linked value proofs](../values_proof/README.md) for
the two length domains and all four placements of these loops.

[The independent C driver](../paired.c) checks every ordinary entry
against the same case family including both guards. [The timer](run.c)
uses a separate initialized 1,024-word array and cut 491 per batch.
Generate the full result in place, then reuse that array for the
remaining calls. Short batches set right word seven to zero before
timing. Check return totals and every final word outside the timer.
Each cell in [split.csv](split.csv) is total nanoseconds over six
measured rounds following a warmup. Each round has 1,024 full calls
or 48,000 short calls. The five distinct entries and one repeat
rotate through every position. K's C bridge checks a status and
reads a result. Rust returns a word directly. Both use exclusive
storage supplied by the caller. Only the Rust FFI conversion needs
unsafe. The forced Rust helper permits a tail branch. Neither
handwritten K machine body is timed.

The table printer reports K/indexed, K/Rust, K/forced Rust,
repeat/K, clipped/K and clipped/Rust in that order. Indexed is the
[one-slice K control](indexed.lsrk). Ratios are paired process
medians. Each interval uses 4,000 resamples of the process ratios
within one link order and workload. Use the repeated K as a check
on timing variation.

## Packed Ibex3 results

The [solver driver](../driver.c) with `JOINED` gives **every**
arm the same backing array for both outputs. The first output
starts one word after the leading guard. The second follows the
first with no gap. For both K entries the addresses and lengths
presented to the inner solver are identical. The extra outer
entry constructs the two views itself. Each untimed test compares
the status and all six columns with the external answer plus
guards. Column five's original storage is an unused sentinel.
The timed batches start with zeroed outputs and include reset
and validation. The full 765-case replay precedes timing in every
process. The 66 Mini and 47 Dashboard complete solves each run
12 times per round, five measured rounds after one warmup.
[Joined times](joined.csv) use the original crossing units and
[summary order](../README.md#time-the-solver). Entry means joined K.
Original and matched refer to [the Rust control](../../starts/controls/rust.rs)
before and after [the scheduling patch](../matched.patch).
The [assembly implementation](../../starts/controls/expert.s)
is unchanged. The solver controls exclude application construction,
consumption and shipping Rust.
