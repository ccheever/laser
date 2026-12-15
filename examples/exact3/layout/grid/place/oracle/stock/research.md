# Grid placement follow-up on Linux

This supplement concerns only repeat.rs and placement.rs. The lead retained
the lane's edge and repeat work and took ownership of place while this
lane was stopped. The integrated group uses the lead's placement session.
The independent implementation checkpoint is f3987b028. All measurements
here use the integrated sources at 2cd2451f3 with compiler 9d7587d8 and
the Rust pin fa6a2bcc. The proposed retirement change is measured separately
for correctness only.

## Native results

I staged place, shared.lsrk and the parent oracle in scratch, then ran
`./check.sh`, `./check.sh stress` and `./check.sh bench`. The [group
run](linux/evidence.json) passed 472 tests in each of native release,
ASan with UBSan, and Pilot. The regenerated oracle/vectors.txt matched
the checked-in bytes. Lean approved 16 sites in the portable join with
36 residual checks, and 204 in the owner with 111 residual. These counts
are unchanged from compiler 2f0700f0. The suite also passed 243 owner
sequences and rejected 36 targeted faults. The stock grid and block
tests ran with both Rust bodies bypassed. All 65 grid and 181 enabled
block tests passed, with four block tests ignored.

The [stress run](linux/stress.json) compared 478,914 steps, 3,637
completions and 459 refusals. It checks final output and retires the
session without checking the length of the release queue. That distinction
explains why this run and the integration tests pass despite the finding
below.

## Fixture coverage and Wasm

The [supplemental run](evidence.json) recorded 241 requests in a separate
reference copy of the full grid test suite. Deduplication left seven
positioned edge inputs, 19 repeat plans and 52 placements with 31,167
steps. Observers restart the child walk, using the original geometry
and breadth answers. The comparison covers three 2,000-child traces.
It checks each charged step of the shadow placement through completion
or refusal, even if a surrounding frame would stop sooner. It does not
measure how the outer scheduler divides work. Timing and integration
builds have no probes.

An earlier compiler copied large byte slices during word reads, so I
tried splitting the three large traces out and inlining the reads.
Update 4 runs all 78 in a single test with ordinary gd_word calls and
no Pilot fuel exhaustion. It also removes the missing LaserArena
diagnostic on Wasm. All 550 cases, including the 472 group checks,
passed on freestanding wasm32 under Node. This runs the actual K maps
and phase algorithm within a call. Rust still provides child traversal,
geometry and track breadth answers at the adapter boundary. The Wasm
run exercises the algorithm separately from the native owner ABI.

## Release queue discrepancy

A cancellation during gathering leaves ordered keys. Later stops also
exercise wide words, the active cursor map and two coverage maps.
FragmentArena::retire_values drains lists of eight or fewer immediately.
It queues each longer list separately. The current native adapter
destroys all draft storage and queues only the published coverage maps.
The release comparison on the current group failed with this output.

```
dense=false, after 10 steps, Rust=10, K=0
dense=false, prefixes=225, mismatches=190, max=90
dense=true, after 10 steps, Rust=10, K=0
dense=true, prefixes=215, mismatches=180, max=90
assertion `left == right` failed: unequal release queue lengths
  left: 370
 right: 0
```

The proposed owner counts coverage keys when first inserted. At retirement
it freezes the session and reports five separate lengths. The adapter
passes iterators of those lengths to the frame, holding the K session
until the last iterator drops. Each callback consumes one plain arena
record. No map lookups are allowed after retirement. The host queues
transferred coverage after publication as before. K retains arena capacity
until the last session reference drops. This checks work counts and
does not establish the same per-step memory footprint as Rust.

The [patched run](retirement.json) matched all 440 prefixes and passed
the native owner and integration suites. The relevant files belong to
the lead. The patch remains outside the production join and the lead's
two rung 3 coverage rows are unchanged. Treat the placement claim as
partial until the release difference is resolved in that join.

## Baseline

The [paired samples](linux/placement.csv) cover 512 placements per arm
of the same 48-child fixture, alternating first arm. The [summary](linux/placement.json)
shows K took 97.09% longer at the median, with sorted ranks 4 and 12 at
92.94% and 102.09%. The median change between two Rust measurements
was +0.27%. All three launches per arm reported 1,572,864 bytes peak
RSS. That coarse measurement cannot isolate the cost of the arenas.
The [line microbenchmark](linux/bench.csv) took 243.10% longer at the
median of ten pairs. These shared-host results include boundary calls
and result transfers. They do not isolate K code generation or justify
replacing the shipping Rust solver.

## Mutation checks

The [additional sample](linux/kmutate.tsv) uses kmutate with seed 1,
four faults per implementation file and two workers. I staged the group,
the parent oracle scripts and shared.lsrk in scratch. For the six files
in SOURCES the command was `python3 oracle/recheck.py place` from the
staged grid root. For owner.lsrk it was `cd place && ./check.sh owner`.
Each command passed on the unchanged copy. No fault survived among the
28 sampled. The sample is separate from the 36 targeted cases.

The [five proposal mutations](mutations.tsv) independently omit the
ordered batch, wide words, cursors, inline coverage and block coverage.
The same prefix test rejected each one specifically on the queue length
assertion. Run `python3 oracle/stock/mutations.py` from place.

## Earlier harness failures

The previous independent draft hit a stale native link twice with
`rust-lld: error: undefined symbol: laser_host__ko7_GdPlace_d71f35874ff6ed35_align`.
Each overlay now links in a fresh Cargo target. A mutation anchor in that
draft failed with `AssertionError: [('span: s.auto_span', 2)]` because
two sites matched. The integrated runner requires one match per anchor
and all 36 passed that check. The first isolated copy for kmutate omitted
a parent Python module and failed before seeding with
`ModuleNotFoundError: No module named 'replay'`. Staging the parent
oracle scripts fixed the harness. No draft result contributes to
the group totals.
