# Directional shadow results

## Where the work runs

K owns cascade splits, the eight-corner sphere, normalized axes, projected
depth range, texel snapping, guard margin and final matrix words. It
borrows 16 camera words and a G3Shadows record and writes up to three
matrices into caller storage. The producer still owns view keys, reuse,
publication and eviction. K selects the commands, names, bias, sampling
order and shader fragments. The Rust adapter submits those commands and
retains the renderer handles. Both rigid and moving producer paths use
the same K plan. Only static Rust constants use a build-time K call.

## Evidence

The standalone replay compares 16 guard rows, seven classification
boundaries, 201 camera fits, 20 shader outputs and 12 registration traces.
The first 101 camera inputs follow the original maximum-radius and short
padding cases. The remaining inputs vary projection, shift, orientation,
aspect, clip distance, map size, quality and fault flags. The harness
compares the publication decision, exact split bits, all matrix words,
the guard result and destination sentinels. Classification includes both
neighbors of the tolerance and Rust's minimum with NaN. A separate Rust
recorder executes the original rigid registration function. The command
stream covers one to three cascades, local shadows and bias on and off.

The integrated test captures actual camera, direction, flags, room,
settings and returned matrices. A second executable replays each input
using the unmodified Rust fit. The first unfiltered release run produced
79 matching fit rows. The unfiltered development run produced 810 and
had the same unrelated Bun failure as stock. The combined check also
runs all five sun modules with debug assertions. All 39 development
tests called K. On this host 31 reached the sun group. Seven shadow
cases exercised values alone and the invalid-radius test used K settings
before Rust producer validation. No credit is claimed for the producer.
The instrumentation records successful native returns on named test
threads and excludes anonymous workers.

## Mutation and timing results

All 20 directed edits failed a native comparison. The separate seed-1
kmutate sweep rejected 40 of 40 cascade edits, 40 of 40 plan edits,
40 of 40 shader edits and all 35 quality edits with no timeouts.
The literal template file had no seedable expressions. The first sweep
missed the NaN and exact tolerance branches and a write at zero capacity.
Extracting the original classification tail into the oracle and testing
zero- and one-byte shader loans caught all three. A concurrent fixture
refresh invalidated one unchanged-copy check. It passed after regeneration.

The [recorded baseline](oracle/bench.json) compares 8,192 fits of the
same shifted perspective camera with three high-quality cascades.
Two warmup pairs precede 11 alternating measurements. Median times
were 1.670 ms for Rust returning packed words, 2.642 ms for K through
the ABI and 1.620 ms for the typed Rust API. The median paired change
was +75.1%. Repeating Rust alone varied by +49.0% on the shared host.
Each isolated process peaked at 2,113,536 bytes. The workload measures
a fit, excluding shader compilation, the cache and GPU submission.
