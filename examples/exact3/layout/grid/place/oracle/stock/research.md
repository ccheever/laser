# Grid placement follow-up on Linux

This supplement concerns only repeat.rs and placement.rs. The lead retained
the lane's edge and repeat work and took ownership of place while this
lane was stopped. The integrated group uses the lead's placement session.
The independent implementation checkpoint is f3987b028. The lead
integrated the retirement change in f33ada5af. This run uses the
shared coverage sources at 03cc742837, compiler
3214567e49a7c269f30b969994aa3e2fde1541a2 and Rust reference fa6a2bcc.

## Native results

I archived the merged grid sources into a clean directory on Linux
x86-64 and ran `./check.sh`, `./check.sh stress` and `./check.sh bench`. The [group
run](../../evidence.json) passed 488 tests in each of native release,
ASan with UBSan, and Pilot. The regenerated oracle/vectors.txt matched
the checked-in bytes. Lean approved 15 sites in the portable join with
37 residual checks, and 220 in the owner with 117 residual. The owner
includes the published coverage functions and the private cursor lookup.
The suite passed 258 owner sequences and rejected 40 targeted faults. The stock grid and block
tests ran with both Rust bodies bypassed. All 65 grid and 181 enabled
block tests passed, with four block tests ignored.

SHA-256 checks of the archive found no changed tracked files after the
run. The two K libraries also built without RUST_TREE or EXACT3_BASE.
The Linux benchmark now uses the external time command for peak RSS.
The Darwin branch uses the corresponding byte count from time -l.
No macOS arm64 host was available for independent verification.

The [stress run](../stress.json) compared 478,914 steps, 3,637
completions and 459 refusals. It checks final output and retires the
session without checking the length of the release queue. The separate prefix
test covers that behavior.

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
diagnostic on Wasm. All 594 cases, including the 488 group checks,
passed on freestanding wasm32 under Node. This runs the actual K maps
and phase algorithm within a call. Rust still provides child traversal,
geometry and track breadth answers at the adapter boundary. The Wasm
run exercises the algorithm separately from the native owner ABI.

## Boundary behavior and live calls

An earlier adapter unwrapped the conversion of a fixed-track count from
usize to u32. A template without a repeat can reach count before the
placement limit rejects it. For example, 4,294,967,296 must reach that
limit intact. The new K path retains u64 for wide counts. For a present
repeat the K guard checks invalid insertion and empty tracks before
checking space, and checks space before requesting gap resolution.

In addition to the 78 harvested inputs the replay covers 11 Rust-derived
repeat limit cases, three private geometry inputs around a zero
minimum, five signed extent boundaries and nine private K tests.
The growth tests use extra instances of both table functions with a
ceiling of eight slots. This
exercises the last successful doubling and the following refusal without
allocating hundreds of millions of slots. Actual allocation at that
scale was not measured.

The adapter probe checked 59 cases and separately replaced each of 26
binding calls with an incorrect successful return before entering K.
Every run reached its specific bypass and failed a comparison or assertion.
The coverage bypass returns a miss without entering K. A separate
control calls K and then sets the returned delta to zero. Both must
fail against the original ordered map. The integrated tests link clean
bindings.

## Release queue discrepancy and fix

A cancellation during gathering leaves ordered keys. Later stops also
exercise wide words, the active cursor map and two coverage maps.
FragmentArena::retire_values drains lists of eight or fewer immediately.
It queues each longer list separately. The previous native adapter
destroyed all draft storage and queued only the published coverage maps.
The original two schedules disagreed at 370 of 440 stops.
The expanded [comparison](retire.rs) also checks column flow, one or
both coverage maps disabled, a track-limit refusal after gathering
seven, eight or nine ordered entries, and 80 distinct wide rows.
Before the fix, the comparison failed. Selected output follows.

```
dense=false, column=false, mask=3, children=36, refused=false, prefixes=225, mismatches=190, max=90
dense=true, column=false, mask=3, children=36, refused=false, prefixes=215, mismatches=180, max=90
total=2924, mismatches=2412
assertion `left == right` failed: unequal release queue lengths
  left: 2412
 right: 0
```

The frame drains lists of eight immediately. A list of nine takes
ten drain operations, including the final iterator exhaustion. The
first difference occurred after ten placement steps with nine queued
keys, when Rust needed ten operations and the adapter needed zero.

The integrated owner counts coverage keys when first inserted. At retirement
it freezes the session and reports five separate lengths. The adapter
passes iterators of those lengths to the frame, holding the K session
until the last iterator drops. Each callback consumes one plain arena
record. The owner rejects lookups after retirement. Groups 3 and 4
consume both key counts even when sizing has read the published
deltas. The Rust carrier holds no maps. K retains arena capacity
until the last session reference drops. This checks work counts and
does not establish the same per-step memory footprint as Rust.

The [production run](retirement.json) matched all 2,924 prefixes and
passed the native owner and integration suites. Both group rows are
complete at rung 3. The parent now reads them directly from this
group. See [the handoff](../../NOTES.md).

## Baseline

The [paired samples](linux/placement.csv) cover 512 placements per arm
of the same 48-child fixture, alternating first arm. Both arms now
query every line through the end boundary, including misses. This
changes the workload from the earlier traversal of occupied keys.
The [summary](linux/placement.json) shows K took 95.68% longer at the
median, with sorted ranks 4 and 12 at 78.70% and 101.77%. The Rust
control changed by +0.75% at the median. Median peak RSS across three
launches per arm was 2,359,296 bytes for Rust and 1,572,864 for K. The coarse
measurement cannot isolate the cost of the arenas.
The [line microbenchmark](linux/bench.csv) took 196.38% longer at the
median of ten pairs and peaked at 2,359,296 bytes in the mixed process.
These shared-host results include boundary calls
and result transfers. They do not isolate K code generation or justify
replacing the shipping Rust solver.

## Mutation checks

The [sample](linux/kmutate.tsv) uses kmutate with seed 1 and 40 edits
per implementation file. The new charge and automatic-span vectors
target phases.lsrk and order.lsrk. Those two samples ran again on
3214567e. The unchanged ownership checks retain the owner sample
from 8258049c2b on that pin. The four remaining samples for cells,
cursors, lines and repeat come from 03f4c9a384 on 9d7587d8. These
are historical results, separate from the current targeted checks.
[Input hashes](linux/kmutate-inputs.json) identify the source,
vectors, tests, shared inputs and full pin for each set. The combined
input digest covers the compiler, rust and inputs fields serialized as
sorted compact JSON. The sample digest covers the relevant TSV data
lines in file order with their trailing newlines.

All seven unchanged copies passed. Of 280 mutants, 270 failed the
combined replay. This includes A7, rejected
solely for an inconsistent K presence flag. It cannot change a Rust
adapter result. These are counts of test failures across both public
and private inputs. Each of the ten survivors has a
[reason](../../mutation-survivors.tsv) keyed by file, line and both
expressions. Rechecking the line contents and the multiset of edits
matched every entry. This sample is separate from the 40 targeted cases.

Stage shared.lsrk, shared/ and place under a temporary grid root. From that root
run the following command for each file in place/SOURCES. Use the same
command with place/owner.lsrk, one job and
`cd place && python3 oracle/stock/retire.py` as the run command for the native owner.
Provide the pinned environment to the workers and put the output outside
the copied tree.

```sh
kmutate "place/$file" --root . --jobs 1 --out "$CARGO_TARGET_DIR/$file.tsv" \
  --run 'cd place && python3 oracle/stock/recheck.py'
```

The six non-owner checks build the joined mutant for Wasm and replay the
committed targeted and limit vectors, plus private guard cases. The owner
check binds a new native library to the recorded transactions and
compares retirement with the Rust frame.

The [neighbor tests](survivors.lsrk) exercise equality and the adjacent
values for signed extents, minimum starts, maximum spans, cursor locks,
repeat capacity and negative gap clamping. The [driver](survivors.py)
applies each documented survivor separately and checks that these private
observations still agree. The [four probes](linux/neighbors.json) passed
unchanged and with each of the ten edits. The explanations in the TSV
cover the general case.

The [five retirement mutations](mutations.tsv) independently omit the
ordered batch, wide words, cursors, inline coverage and block coverage.
The same prefix test rejected each one specifically on the queue length
assertion. Run `python3 oracle/stock/mutations.py` from place.

## Coverage probe development

The first comparison visited every line even with a u32::MAX track
override. That meant over four billion lookups for twelve occupied
tracks. I stopped both draft runs with SIGTERM. The revised check
visits every stored endpoint, its two neighbors and the limits with
their neighbors on that oversized grid. It still checks every line on
ordinary grids. The clean archive run starts from the revised sources.

## Earlier harness failures

The previous independent draft hit a stale native link twice with
`rust-lld: error: undefined symbol: laser_host__ko7_GdPlace_d71f35874ff6ed35_align`.
Each overlay now links in a fresh Cargo target. A mutation anchor in that
draft failed with `AssertionError: [('span: s.auto_span', 2)]` because
two sites matched. The integrated runner requires one match per anchor
and all 36 original anchors passed that check. The first isolated copy for kmutate omitted
a parent Python module and failed before seeding with
`ModuleNotFoundError: No module named 'replay'`. Staging the parent
oracle scripts fixed the harness. No draft result contributes to
the group totals.

An initial clean build forced Cargo release LTO off while rustc linked
the harness with ThinLTO. It failed with `failed to get bitcode from
object file for LTO (Can't find section .llvmbc)`. The runner now sets
ThinLTO for both. The first Wasm mutation driver called private helpers
and failed with `TypeError: Function.prototype.apply was called on undefined`.
Exporting those helpers only in the probe join fixed the unchanged copy.
