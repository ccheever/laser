# Check the loop in the linked executable

[LLP 0049.012.009](../../../../llp/0049.012.009-linked-iterations.rfc.md)
connects a typed four-word operation to two other pieces of evidence.
Lean proves what the scheduled K caller computes and runs a symbolic
check over the words of the named entry. The compiler also emits a
theorem about the location and extent of every accepted row transfer.

## Try it

On Darwin Arm64, use the [unroll setup](../unroll/README.md#reproduce-the-measurements)
through its `run.py build` step. Keep the same `LASER`, `LASER_LEAN_CHECK`,
`IBEX3` and `work`. Use absolute paths. The images and source files must
remain in their original directories. From this directory run

```sh
unset CARGO_TARGET_DIR
python3 -Bu replay.py "$work/study"
python3 -Bu pop.py "$work/study"
```

Use a fresh study for each run. The first command checks the previous
executable layouts and rebuilds the six scheduled variants. The second
builds, links, checks and measures population count. To summarize just
the [saved samples](pop.csv), use `python3 -B pop.py`.

For another build, link normally first, retaining the external symbol.
Repeat the original `laser build` with a fresh output directory, the
same source, selection, symbol prefix, toolchain and flags. Append
`--require-linked-fold zero=/absolute/path/to/image` to count zero
results, or `--require-linked-fold raw=/absolute/path/to/image` to add
the packet results. Use this with `--prove-asm`, `--emit-caller`,
`--require-loop-words` and `--unroll-loop`. See the exact arguments in
[replay.py](replay.py) and [pop.py](pop.py). A path to an archive
doesn't suffice. The check reads the image without executing it.

## Read the evidence

Look in `caller_model.linked_fold` for the image digest, symbol,
address, word count, loop header, schedule and theorem names. Inspect
`caller.lean`. The independent application exercises append
[Empty.lean](Empty.lean) or [Count.lean](Count.lean). These give the
common fold a meaning in terms of filtered rows or individual bits.
[Refuse.lean](Refuse.lean) changes operands directly in Lean data.
It also distinguishes a correct serial sum from a demanded split.

`Fold.Image.transfer_window` proves a conditional fact about the
symbolic state. Whenever the transfer succeeds and the range covers
the cursor, its offset is 32 times the logical row number and the
whole window fits. `Fold.checked` proves that the checker accepts
this entry. Its correspondence to physical execution is still trusted.
The entry check assumes a valid shared array. It leaves the source of
that borrow and the route taken by other callers open. In particular
`linked_verified`, `call_site_verified` and `checker_soundness_proved`
stay false. Neither scan runs inside the shipping emitter.

## Reproduce the comparisons

The [driver](pop.rs) checks all lengths from 0 through 519 words,
then every live-in and live-after vector from two real Ibex3 programs.
It compares the K result against the original Rust sets and six
other Rust controls. [Matched Rust](same.rs) uses the same assembly
packet and four independent partials. [External Rust](../batch/external.rs)
uses intrinsics across the same ABI. The [other controls](../batch/driver.rs)
include two versions that delay the horizontal reduction.

Four link orders vary the positions of K and external Rust. Each of 48
paired processes per order times 64 scans per arm and application.
The [summary](../joint/summary.py) resamples link orders and paired
processes within them. The [allocation run](memory.txt) measures
requests and additional peak bytes during the scan. Input construction,
the separate application proofs and linking are outside the timer.
