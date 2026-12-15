# Axis sizing study

Measure the fractional-track fixtures through optimized LayoutJob calls on
the same input sequence. Alternate stock and K runs, check width vectors,
report elapsed nanoseconds and peak RSS per process. Treat these pairs as
a baseline only. Include job and adapter costs. No replacement claim.

## Fraction search

Eight harvested width sequences passed native, forced ASan/UBSan and Pilot
after a failed run exposed a missing u64 conversion. The local tracks
dependency in track_math.lsrk uses LuWide from the lead's unit snapshot
and reduces to the leading 32 bits plus a sticky bit before binary32
rounding. Candidate indices are axis-local. Overlapping intrinsic searches
must reset every visited flex flag. This slice covers definite inputs only.

## Finalization

The same eight inputs now check the synchronous finalizer as well as the
incremental search. LayoutUnit addition and narrowing come from the
vendored layout unit. The synchronous path skips intrinsic flex expansion
when there is no definite basis. Allocation failure returns an out-of-unit
sentinel and the caller discards the draft. Subsequent traces add
overflow, gap and alignment comparisons.

## Resumable owner

The prefix array also indexes span groups, with key zero for the flexible
group. Item links keep collection order and allow the four-entry backward
search. The allocator releases all arenas on owner destruction. Local K
spread helpers keep the planned maximum in a per-track slot and pop the
dirty list in reverse order. Definite and intrinsic flexible searches
reuse candidate storage with a fresh count. The vendored layout API and
unit snapshot are supplied by the grid lead. No base helper was needed.

Initial three-arm runs matched 56 axes including per-step progress and
debug limit work. A separate native overlay passed grid and the default
block suite. An extra ignored block run found a failure on uncached seed
1. The stock run emitted the same two debug trees byte for byte.

## Differential coverage and regressions

The final corpus has eight original width vectors and 64 axis traces.
The axis harness compiles the original private modules alongside a
Rust driver. It records 3,885 calls, including a refusal before collapse.
The steps carry the progress tag, collection order and debug limit visits.
The replay also compares per-track limits, frozen flags, collapsed holes,
all alignment tags, saturated areas, edges and simple finalization. The
frame charges one credit before dispatch. The scheduling tests and the
fixture harness cover that outer loop. The axis trace itself has no
scheduler credit balance to mutate.

The first spread and stretch mutations survived the initial inputs.
A spanning-only group now distinguishes single and multi-track rules in
trace 56. Trace 24 applies stretch to several auto maxima. A private test
initially reported `FAIL test_gd_sz_recent: pilot=Ok(0)` in all three
arms because the synthetic group lacked an active minimum stage. It
now supplies the auto-minimum flag. The other private probes cover a
nonzero refusal slot, a stale frozen flag and exhausted arena pushes.
An exhausted arena is tested after filling it to refusal because Pilot
and native capacities can differ. The successful production path uses
unbounded arenas. No system allocator fault was injected.

## Portable build

The fixed grid declarations are shared unchanged. A source join remains
necessary for records in call signatures, nested records, edited state
and explicit targets. The native owner is separate from the ordinary
join. The unmodified arena version fails the freestanding build with
`unknown type name 'LaserArena'`. The replay generator replaces arena
access with generated K readers and writers for 32 rows per array,
using a 1 MiB Wasm stack. Node checks all 64 axis traces. This verifies
bounded sizing on Wasm. Native session allocation, lifecycle and storage
growth remain outside the Wasm result.

## Measurements

[Raw samples](oracle/bench.csv) and [summary](oracle/bench.json) cover
eleven paired rounds of 2,000 complete jobs after warmup. Each round
runs the original fixture assertions. The K sample is between two Rust
runs whose order alternates. Cargo release builds and optimized ThinLTO
drivers use the same Rust harness. The K owner is built separately with
release optimization and Lean. The median paired change was +9.33%
with the middle half from −3.70% to +33.80%. The Rust repeat ranged
from −34.87% to +61.11% over the middle half. GNU time reported
2,359,296 bytes peak process RSS for each sample. That resolution
cannot separate owner storage from process overhead. The comparison
includes FFI, copying and one-credit scheduling. It provides no evidence
of speed parity or isolated allocation costs. Keep shipping Rust.

## Supplemental failure

The regular grid and dependent block suites exclude no enabled test.
The additional ignored block tests were run on both trees. The output
below is from end_to_end_reuse_and_receipts.rs line 146.

```text
test bounded_runs_and_cancelled_restart ... ok
test insertion_reuse_without_origin_and_incremental_equals_fresh ... FAILED
assertion `left == right` failed: uncached seed 1
test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 3 filtered out
```

The first discrepancy in each run is node 5's key, SpaceId(11) versus
SpaceId(0). The complete left and right tree dumps match across builds.
Their joint SHA-256 is recorded under supplemental in evidence.json.
This failure remains unresolved in the pin and is excluded from passing
totals. The million-line clamp and link-map tests remain ignored.
