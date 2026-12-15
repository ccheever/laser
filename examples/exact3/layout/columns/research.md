# Column solver experiments

## What ran

[Gate commands and counts](evidence.json) cover Exact3 fa6a2bcc and
Laser dc92ac9b. The reference stays intact. The first slice put the
Rust intrinsic factory behind a one-step observer. It used the real
8-child and 64-child restart scenarios, then empty, zero-credit and
seeded spanning inputs. The 206 answers matched all three builds.
Inverting the span bit failed replay. A borrowed four-word cursor
keeps the operation allocation-free inside K.

The final build verifies the native owner including generated owner
entry points. Lean approved 1,032 of 1,512 sites. The remaining 480
sites retain checks. The optimization certificate does not establish
equivalence of the solvers.

| Evidence | Scope |
|---|---|
| [Percentage vectors](oracle/gaps.xz) | 339,480 private Rust Gap results, grouped into 111 K tests. The joined decimal service also answers at both ends of each count sweep. |
| [Frame vectors](oracle/vectors.xz) | 20 original integration tests and 8 additional cases, 10,190 frames and 181,998 polls. The extra cases include seed 0x5c19, forced breaks, a spanner, text, edited positions and depths 62 through 65. |
| Direct replay | 79 bounded frame tests, one admission test, two private protocol tests and 55 refusal tests, in addition to the 111 percentage groups. Native O3, ASan/UBSan and Pilot run the same 248 tests. |
| Faults | [21 separate source mutations](oracle/seeds.py). A separate diagnostic substitution run changes 65 return sites together. Each of the 55 layout refusal cases must fail. Intrinsic spanner refusal has its own admission seed. |

The observer wraps the factory in scratch test copies, then the integration
gate runs the original Rust tests unchanged. The observer records the
style and graph projection, request identity, work and budget changes,
refusals, final geometry in traversal order and record bytes. It compares
the entire normalized native stream, including 10,000 mount/remove cycles
and the 100,000-box small-stack case. The latter uses iterative K stacks.
Both Rust and K call the original block and graph services at integration.

## Allocation, interfaces and dependencies

The frame owns separate K arenas for style, fragments, lines, runs,
continuations, pieces, placements, scroll and positioned work. A breadth-
first index makes each parent's children a range. Two iterative depth-first
walks scan candidates and construct pieces. Trial pieces are discarded
after each balancing cut. The graph owns its fragment and line allocations.
K tells it which pieces to borrow, materialize, retain, publish or release.
The adapter drains pending holds when the job drops a frame.

The layout graph and directory examples informed the indexed storage.
The production dependencies are checked in unchanged. The join uses
the layout API's unit snapshot, schema, budget, core types, percentage
arithmetic and graph overflow logic. Older local anonymous-key and
overflow helpers gave way to these producers. The continuation writer
uses base snapshot 003's BaseCursor and base_write_le after checking the
whole output capacity. The four-byte reads use the K slice operation.

The block snapshot contains the shared schema and bands. Bands have no
column solver calls. The following local operations and service loans
still matter until the wider layout port is assembled.

* `lc_used` applies the block metric bounds to a proposed content size.
  The original block service resolves the input metrics, margins and
  style lengths. Its K geometry group is absent at this checkpoint.
* `lc_finish_piece` reconstructs line bounds and baselines from projected
  rows. Actual line slicing, interning and positioned child solving use
  block services requested by the owner. Those groups are absent too.
* The Rust layout type hides its decimal coefficient. Its sum_against
  service returns whole units and a fraction. The joined K interface
  accepts LaAuthoredPercentage directly. K performs the wide sum, carry,
  clamping and track geometry in both paths.
* `lc_band_index` implements two equality policies and the exact Rust
  comparison charge on an arena. The base sorted-slice lookup has no
  probe count or upper-bound mode. `lc_floor` uses saturation and a
  correction for negative fractions. The base libm floor row is open.

## Misses and corrections

* An unresolved floor_f64 call passed native build and verification.
  Both gap tests failed. The observed outputs included `left: 3 right: 130`
  and `left: 1 right: 2147483647`. The current K uses lc_floor.
* The hourly anchor case got (36000, 40320) instead of (36000, 960).
  Storing the local anchor removed a second document offset.
* Disabling the leading split passed all 68 initial differential tests.
  A balance can move the limit above the leading margin. Fixed-height
  fixtures now use offsets 19, 20, 21 and 100 at limit 20. The last three
  reject the seed with work mismatch 113.
* In the new reuse fixture, traces measured 12,828 and 13,484 bytes.
  K allocated an unnecessary replacement for an unchanged parent, adding
  a release step. The old projection also lacked the retained children.
  K now compares ordered identities and offsets. Both traces with these
  loans measure 13,156 bytes. An intermediate gate spanning two fixture
  revisions ended in `AssertionError` on stock versus actual. The rerun
  uses the same complete corpus on both sides.
* The first private case 149 reported `pilot=Ok(118)` and both native
  arms returned 118. That test returned one plus the unexpected tag.
  Its input had represented scroll data, triggering 117 first. The revised
  input supplies absent scroll data and a saturated band start.
* Relocating one scratch run linked old native code with new bindings.
  The linker reported `undefined symbol: laser_host__ko8_LcSolver_3608106e8d608b9c_method2`.
  The overlay now owns a distinct Cargo target directory, and build.rs
  declares both path inputs. The recompiled native stream matched Rust.

## Authoring and target limits

Sibling imports at this compiler pin handle plain integer fields. LaBudget
and LaMinMaxSizes share a schema with nested records and sums. A single
join preserves these types and the arena arguments. Only the resolved
BaseCursor import is removed. Copying a nested value into a local before
editing it and assigning it back works. Direct nested assignment produced
`invalid assignment target`. Binding a loop bound to a local before
iteration avoids a Lean cutpoint failure. Multi-line constructors and
the C keyword inline as a field name also needed changes.

The full owner remains native. The compiler reports
`--target requires standalone check, verify, build or native test`.
A standalone arena reproducer gives
`error: use of undeclared identifier 'LaserArena'`.
The portable subset builds with Lean for wasm32 and runs admission,
count and gap checks in Node. Bounded wide products use wrapping
multiplication because checked Wasm multiplication needed __multi3.
The operand bounds in the code keep those products representable.

## Baseline and weak evidence

The named workload is intrinsic admission of 64 children with one credit
per poll. Seven alternating release pairs each create and drop 40,000
frames and check 2,560,000 visits. The same registry, input tree and Rust
caller measure the original solver and the K bridge. The [raw pairs](oracle/bench.json)
give median elapsed times of 34.58 ms for Rust and 48.19 ms for K.
The median paired ratio was 1.38. Median process peak RSS was 2,748 KiB
for Rust and 2,672 KiB for K. Process peaks include the runtime. They do
not isolate allocations. No timing threshold was applied. A complete
layout also copies tree and fragment loans and sometimes scans by id.
This experiment gives no full-layout speed or memory parity claim.

The bounded replays sample repeated and large frames. They check the
solver through the external positioned request, compare immediate
placements and validate continuation bytes. Native observation covers
nested geometry and final replies. The shared input projection could
omit an unobserved distinction. The unmodified suites provide a separate
check. The diagnostic substitutions test each message class, without
isolating every individual path to the same diagnostic. Allocator
exhaustion, malformed host rows and foreign traps were not injected.
The bridge expects valid graph loans and successful binding allocation.
A K trap leaves the charge unknown. No shipping change or independent
review is claimed.

## Reproduction checks

With RUST_TREE pointing to an absent directory, `./check.sh build`
produced the same owner source hash. The coverage paths match every
Rust source or integration test at the pin. The 27 vendored files match
their sources byte for byte. The 25 layout files include the unit version
shipped with layout/api. The two base files are from snapshot 003.

## Additional block checks

All 22 original column tests passed including the five hourly cases.
The default dependent suite passed 181 tests and ignored four. I also ran
both ignored tests in end_to_end_reuse_and_receipts on the original tree
and the native overlay. Bounded cancellation and restart passed on both.
The insertion test failed on both. Its generator builds block, flex and
text nodes with no column container.

```
test insertion_reuse_without_origin_and_incremental_equals_fresh ... FAILED
panicked at layout/block/tests/end_to_end_reuse_and_receipts.rs:146:9:
assertion `left == right` failed: uncached seed 1
test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 3 filtered out
```

At the first mismatch inside each assertion, node 5 has SpaceId(11) in
the canonical tree and SpaceId(0) in the uncached result. The full
100,260 bytes of assertion text, including both trees, match across
builds. The [compressed output](oracle/hourly-failure.xz) has decompressed
SHA-256 4121542e8dab0508798167f59506e67a5fbb40bfbc077250fd1034f3a7b91e3c.
The supplemental check preserves both failure counts and compares this
payload. The passing dependent count excludes this test. The arm64 macOS
measurement and GNU link-map example build remain ignored.
