# Recover the exact answer at the branch

The Ibex3 emitter asks whether a four-word live register set is
empty. Its callers never need the bitwise union itself. In
[the new implementation](words.lsrk) two vector loads and an
OR leave sixteen bytes. Sum those bytes into a halfword and
move it to an integer register. The largest sum is 4,080.
With all words equal to 256 this function returns 2. The
[reference](../batch/words.lsrk) returns 256.

[LLP 0049.012.007](../../../../llp/0049.012.007-observed-results.rfc.md)
explains why the two functions support the same decisions
and counts. Their raw results remain different.

## Reproduce

Use Darwin Arm64 and the [extent setup](../extent/README.md#reproduce-both-measurements)
through `extent.py`, including the pinned offline Ibex3 checkout,
Rust, LLVM and Lean settings. From this directory use the same study.

```sh
unset CARGO_TARGET_DIR
python3 -Bu run.py build "$work/study"
python3 -Bu run.py measure "$work/study"
python3 -Bu run.py results "$work/study"
```

Run `python3 -B run.py` without arguments to summarize the saved
[scans](scan.csv) and [emissions](emit.csv). The separate
[counting build](memory.txt) reports requested allocations
and peak additional live bytes. Ratios summarize paired times
by the median of the four within-link medians. Intervals use
the [two-level bootstrap](../joint/summary.py) over link orders
and paired processes.

[The build](run.py) pins the scalar reference graph, requires the
selected block in the tally loop and asks for full equality of
two typed caller models at every input and fuel. It separately
replays the [predicate](../reference/empty/Emitter.lean),
[consumption](../extent/Consume.lean) and [count](../extent/Tally.lean)
proofs unchanged. [Use.lean](Use.lean) checks the terms of both
generated equality proofs for a direct dependency on `zeroTest0`,
checks the arithmetic limit and gives counterexamples to two
unsound generalizations. The `observations` array in a selection
report lists theorems available to the simplifier. It does not
record which theorem was used.

## Controls

The [driver](driver.rs) checks lengths 0 through 17, 768 one-bit
perturbations, dense and cancellation cases. On both applications
it checks every register set, count and full emitted C string
against shipping Rust. It measures two different questions.

* `scan` counts empty rows with one call per existing live-in or
  live-after vector. The vectors are already built. Controls include
  scalar and SIMD K, freely optimized portable K, scalar and widening
  Rust under the same external interfaces, inline and shipping Rust,
  and [two tuned Rust schedules](../extent/neon.rs).
* `emit` runs the whole AOT emitter from the original bytecode.
  It calls the selected four-word entry at four existing decision
  sites. It never calls the experimental tally. Controls include the
  previous K entries, a version copying the row, matched Rust calls,
  [inline widening Rust](widen.rs), the original code with only the
  representation changed, a rebuilt control and shipping Rust.

A separate counting build measures Rust allocation traffic and
the number of integrated predicate calls. Timed builds omit its
counters. Each of four archive orders runs forty paired processes
with rotated and reversed arms. Each process warms and checks all
arms before timing 64 scans or one emission per arm and application.
Linked comparisons check the actual instruction words against the
objects. They supply evidence about this build. Neither the ABI,
the Rust caller, native lowering nor the final executable has a
whole-program equivalence proof.
