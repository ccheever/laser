# Column solver experiments

## What ran

[Gate commands and counts](evidence.json) cover Exact3 fa6a2bcc and
Laser 2f0700f0 with rustc 1.100.1. The reference stays intact. The first slice put the
Rust intrinsic factory behind a one-step observer. It used the real
8-child and 64-child restart scenarios, then empty, zero-credit and
seeded spanning inputs. The 206 answers matched all three builds.
Inverting the span bit failed replay. A borrowed four-word cursor
keeps the operation allocation-free inside K.

The final build verifies the native owner including generated owner
entry points. Lean approved 1,122 of 1,705 sites. The remaining 583
sites retain checks. The optimization certificate does not establish
equivalence of the solvers.

| Evidence | Scope |
|---|---|
| [Percentage vectors](oracle/gaps.xz) | 339,480 private Rust Gap results, grouped into 111 K tests. Five more boundary sums have paired Rust and K assertions. The joined decimal service also answers at both ends of each count sweep. |
| [Frame vectors](oracle/vectors.xz) | 20 original integration tests and 10 additional cases, 10,193 frames and 182,026 polls. The extra cases include seed 0x5c19, forced breaks, a spanner, text, edited positions and depths 62 through 65. |
| Direct replay | 82 bounded frame tests, one admission test, 40 private tests and 55 refusal tests, in addition to the 111 percentage groups. Native O3, ASan/UBSan and Pilot run the same 289 tests. |
| Faults | [24 separate source mutations](oracle/seeds.py). A separate diagnostic substitution run changes 65 return sites together. Each of the 55 layout refusal cases must fail. Intrinsic spanner refusal has its own admission seed. |

The observer wraps the factory in scratch test copies, then the integration
gate runs the original Rust tests unchanged. The observer records the
style and graph projection, request identity, work and budget changes,
refusals, final geometry in traversal order and record bytes. It compares
the entire normalized native stream, including 10,000 mount/remove cycles
and the 100,000-box small-stack case. The latter uses iterative K stacks.
Both Rust and K call the original block and graph services at integration.

The [continuation comparison](oracle/codec.rs) generates 1,048,576
valid records and 1,048,576 malformed inputs. Both implementations
agreed on all decoded fields, encodings and refusals. The checked-in
K driver invokes the actual codec. The Rust driver calls a disposable
copy of upstream Resume and links the generated ABI bindings separately
to preserve the upstream unsafe-code ban.

The [bypass test](oracle/bypass.py) compiles each of six changes to the
Rust bridge separately. It first runs the callers on unmodified Rust and
on K. Disabling registration, either factory, either step or Drop failed
one or more of these tests. Cancelling after every yield and draining
the release owner exposed a skipped Drop.

## Fault sweeps and runtime calls

I ran kmutate on all 16 production files, sampling 40 changes per file
with seed 1 or every change for types.lsrk. Each copy joined its own K,
built the native solver with Lean, and ran the committed vectors,
refusal cases and private assertions. The owner command also compiled
the host probe. The unmodified copies had to pass before seeding.
The [file totals](mutation-results.tsv) record 603 nonzero exits,
five survivors and zero timeouts across 608 edits. A nonzero exit can
include a compile failure. The separate 24 seeds in check.sh all
required actual test failures in the three-arm runner.

The sweep used the production files at 798ec3ec7 with the committed
79 bounded frames and the three new private regressions. While the
sweep ran, I extended positioned replay and regenerated the frame
stream. The production files remained byte-identical. I applied all
five surviving edits again in separate copies with the final 82 frames.
The [replays](oracle/retrials.tsv) confirm that all five survived.
The [equivalence arguments](mutation-survivors.tsv) cover three track
boundaries, one overwritten field and an unused lookup. The table
also lists the independent review's m8, outside the 608 samples.
The results cover the sampled faults only.

The native entry probe recorded all 154 local K functions and owner
methods. It uses the emitted implementation with entry logging,
including calls by the private tests. The native integration archive
is uninstrumented. The host probe includes ten protocol tests for
loan bounds, panic mapping, outstanding roots, trial disposal,
continuation bytes, retained counts, piece flags and hold order.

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

The block snapshot contains the shared schema, bands and geometry.
The geometry files provide logical axis, style and margin helpers. The following local operations and service loans
still matter until the wider layout port is assembled.

* `lc_used` projects the borrowed metric fields into LbMetrics and
  calls the block producer's lb_metrics_used. The join selects complete
  declarations from the unchanged files. The original block service
  resolves the input metrics, margins and style lengths for this job.
* `lc_finish_piece` reconstructs line bounds and baselines from projected
  rows. Actual line slicing, interning and positioned child solving use
  block services requested by the owner. The combined solver still uses those host services.
* The Rust layout type hides its decimal coefficient. Its sum_against
  service returns whole units and a fraction. The joined K interface
  accepts LaAuthoredPercentage directly. K performs the wide sum, carry,
  clamping and track geometry in both paths.
* `lc_band_index` implements two equality policies and the exact Rust
  comparison charge on an arena. The base sorted-slice lookup has no
  probe count or upper-bound mode.
* `lc_floor` converts binary64 to and from the bit interface of
  base_floor. I replaced the local truncation and correction with the
  shared libm implementation when it landed. The native K result matched
  libm 0.2.16 on 20,472 samples covering both signs, every finite
  exponent, five mantissas and both infinities. The Linux x86-64
  platform result differed on zero inputs, with maximum error zero ULP.
  Eight NaN inputs agreed by class. Payloads and signs were ignored for NaNs.

## Misses and corrections

* An archive at 0259abff4 passed differential replay but the unmodified
  Rust unit tests failed to compile. Both assertions at overlay lines
  538 and 581 reported `error[E0308]: mismatched types`, with
  `expected i32, found i64`. The bridge had exposed the raw K return
  type. Gap::sum now widens the clamped K answer to the Rust i64
  signature. The input to a K unit loan uses a checked conversion.
  All 22 original tests passed after this change.
* The first endpoint fixture tried to cast an untyped 2^63 directly to
  u64. The compiler reported `LSR0105 integer literal 9223372036854775808
  does not fit u32`. A typed u64 binding fixed the test.

* The new compiler rejected the incomplete graph join with
  `LSR0102 unknown K function la_graph_pair` at three call sites.
  Including graph/lifetime.lsrk resolved them. A generation of two and
  index of one now have a packed key assertion of 8589934593.
* At raw basis one, 99.999999999999999% plus -1e-20 px rounds both
  remainders to one. Rust returned one raw unit. K initially returned
  zero because the carry could only be zero or one. The failed
  `test_lc_wide_gaps` assertion now checks the full truncation of the
  nonnegative sum. The private Rust oracle checks the same example.
* The first native entry probe entered 144 of 151 bodies. Adding nested
  controls, parallel rows, aligned leaves and the hourly static anchor
  covered the remaining seven. Three more protocol and size helpers
  now run as well. A first balance fixture carried multi-row state
  into a single-row alignment check and failed `test_lc_balance_edges`.
  It now sets the intended row mode explicitly. Another fixture,
  `test_lc_trial_bounds`, reused a run after distributing the implicit
  break and failed on the unchanged code. Its second call now leaves
  the assigned shares intact.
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
join preserves these types and the arena arguments. The join resolves the BaseCursor import and selects only the block
metric declarations needed for sizing. Copying a nested value into a local before
editing it and assigning it back works. Direct nested assignment produced
`invalid assignment target`. Binding a loop bound to a local before
iteration worked on the starting compiler. Update 2 accepts field
bounds. The replay still needed explicit induction variables for nested
loops to pass the Lean cutpoint check. Multi-line constructors and
the C keyword inline as a field name also needed changes.

The full owner remains native. The compiler reports
`--target requires check, verify, build or native test on a source file`.
A standalone arena reproducer gives
`error: use of undeclared identifier 'LaserArena'`.
The portable subset builds with Lean for wasm32 and runs admission,
count and gap checks in Node. Bounded wide products use wrapping
multiplication because checked Wasm multiplication needed __multi3.
The operand bounds in the code keep those products representable.
The minimal checked product now builds on update 3.

## Baseline and weak evidence

The named workload is intrinsic admission of 64 children with one credit
per poll. Seven alternating release pairs each create and drop 40,000
frames and check 2,560,000 visits. The same registry, input tree and Rust
caller measure the original solver and the K bridge. The [raw pairs](oracle/bench.json)
give median elapsed times of 93.18 ms for Rust and 106.54 ms for K.
The median paired ratio was 1.46. Median process peak RSS was 2,560 KiB
for each implementation. A small Rust launcher prevents the Python
driver from setting the memory floor on all fourteen measurements.
The workload queries getrusage in process. Timing varied under load. Process peaks include the runtime. They do
not isolate allocations. No timing threshold was applied. A complete
layout also copies tree and fragment loans and sometimes scans by id.
This experiment gives no full-layout speed or memory parity claim.

The bounded replays sample repeated and large frames. They check the
requested node, consume external positioned replies, compare immediate
placements and validate continuation bytes. The bounded positioned cases
use automatic axes or pixel insets. The block solver supplies the actual
child layout at integration. Native observation covers
nested geometry and final replies. The shared input projection could
omit an unobserved distinction. The unmodified suites provide a separate
check. The diagnostic substitutions test each message class, without
isolating every individual path to the same diagnostic. Allocator
exhaustion, malformed host rows and foreign traps were not injected.
The bridge expects valid graph loans and successful binding allocation.
A K trap leaves the charge unknown. The [audit response](AUDIT-RESPONSE.md) records
the regressions from the first review. These changes still await the
coordinator's independent recheck.

## Reproduction checks

I extracted a Git archive of 39834a954 into a new directory, ran the full command
and repeated the build with RUST_TREE unset. Hashing all file names
and contents confirmed that neither invocation rewrote the checkout.
This ran on Linux x86-64. macOS arm64 was unavailable. The coverage
paths match every Rust source or integration test at the pin. Counts
use wc -l, which excludes each of the 14 unterminated final lines.
All 31 vendored K files are unchanged copies. The initial 27 match the
producers at Laser 0a3e0296, with the layout/api unit snapshot and base
snapshot 003. The block logical coordinates file matches e1c90be6. The block
geometry and metrics files and the libm integral module match d45a2a5d3.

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
