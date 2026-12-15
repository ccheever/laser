# Findings from the loader port

## Ownership and scope

The unit of integration is a live session. K allocates group slots,
waiter triples, cache key ranges, LRU links, ready positions, fault
queue slots and refusal records in resizable backing loans. A request
to grow precedes publication. Session ids increase independently of
slot reuse. A cancelled id can remain in the ready queue as a tombstone
without referring to a different flight. The last waiter gets the
original response allocation. Cache admission makes a separate packed
copy under the byte limit. Each entry's charge covers its headers and
body, as in the pinned implementation. Published generation metadata
survives eviction so an older response cannot replace a newer answer.

Three source files have K owners for their loader behavior. They are
cache.rs, lib.rs and loaded.rs. The trait surface forwards engine calls
which have no loader state. The adapter supplies the physical allocations
and materializes the requested Rust views. In particular, refusal history
lives in K arrays of positions, tickets, verdicts and URL bytes. It no
longer needs to hold a shadow vector of Rust Turn values.

Four source files remain partial even with passing integration.

* core.rs and faults.rs still need typed Rust object storage for generic
  engine capabilities, live shared Exchange handles, payloads and actions.
  K chooses their order, lifetime and disposition. The adapter preserves
  Rc identity and buffer addresses, invokes callbacks, and constructs
  Rust diagnostics including Debug rendering of the dropped headers.
  The original engine and transport can observe identity across calls.
* launch.rs and exls.rs need the full plan provider. The local stand-in
  in plan.lsrk checks the pinned EXPL magic, version and format digest.
  It accepts dependency observations, bounds the row range, selects
  guards, filters eligible pre-URL rows, and drives publication. The two
  external operations in the adapter are Plan::decode and
  LaunchSet::derive. Their providers in plan/build/codec.rs and
  plan/src/launch_set.rs are still untouched in the plan coverage at
  a4758abd. The projection copies typed fields and edges. A successful
  standalone invocation starting from only arbitrary encoded plan bytes
  still needs those providers. K independently owns the EXLS wire
  contract, SHA-256, URL admission, location and route selection, term
  evaluation, percent expansion, sorted JSON and GraphQL serialization.
  The host renders Rust error strings from K diagnostics.

The adapter bypasses the seven original source modules' implementations.
The overlay keeps public declarations, constants and tests. The generated
bindings are the only unsafe exception in the loader library. The
test-only Rust observations for groups and the ready queue support two
tests that corrupt a private view deliberately. The live scheduler reads
the K tables. The adapter also checks the actual K invariants. Test
mutations selected by Rust's private Seed enum use one-based ordinals
and are disabled by zero in ordinary calls. These controls are separate
from the independent edits applied by check.sh.

## Differential and integration evidence

The Rust oracle links the pinned exact-loader using offline locked Cargo.
The standalone generators read the NIST digest case, EXLS URL lists,
the unconditional GET contract, the crate's Stub and cases.toml.
The wire cases include every cut and single-byte inversion of one valid
manifest plus paired cleartext decisions. The traffic cases observe
duplicate completion and the second request at freshness and stale
boundaries. The cancellation generator uses seed 1247, two to eight
waiters, forced refreshes and permutations of the cancellation order.
It records the started wire tickets and the abort after each cancellation.
The launch generator compares complete URL and body bytes, suppression,
guard safety and cacheability against the Rust resolver. The synthetic
rows extend the original unconditional fixture.

| K suite | Cases |
|---|---:|
| Digest and EXLS round trips or refusals | 211 |
| Cache traffic | 13 |
| Waiter and cancellation traces | 24 |
| Fault tables | 9 |
| History and plan projection | 2 |
| Private loan, dispatch and history checks | 4 |
| Launch rows | 10 |
| Vendored location policy test | 1 |

All 274 pass optimized native, forced ASan/UBSan, Pilot and wasm32 in
Node. 269 are Rust-derived comparisons, four are private checks and one
is upstream. The production builds and test builds use Lean. The
loader has 870 approved and 872 residual sites per target. The launch
join has 3,868 approved and 790 residual sites per target. The
residual counts in evidence.json are retained runtime checks. They do
not represent a proof of all application invariants.

All 17 independent K mutations were rejected by a failing test. They
cover the freshness boundary, duplicate completion, clock, pruning,
fault timing and counts, URL policy, manifest row count, digest offset
and input, last-waiter abort, packed length, drive progress, retained
URL offsets, plan termination, escaping and guard purity. Rejection
requires a nonzero failure count from the three-arm runner. A compile
failure is insufficient.

The much larger integration corpus runs separately. The observer pass
in oracle/harvest.py changes only copied test call sites and adds a
recording module. It runs the linked stock implementation and the
adapter over the same inputs. Its logs contain 19,751 observations in
89 case files. They include start and abort order, URL and header data,
time, ticket, refusal, completion, settlement, delivery and pruning.
Large body and plan inputs are represented by length and a Rust hash.
The harness compares complete log files and publishes the event counts
and SHA-256 commitments in oracle/traces.json. Raw files and generated
K vectors can be inspected in the check directory. Four cases record
only case entry. They exercise a plan predicate, a double-open control
and two test-report comparisons.

The observer restores the tests before the actual gate. The 72 unit
cases and 17 integration cases pass, including the normally ignored
every-app launch walk. The 17 comprise two delivery allocation, four
launch, four refused-history and seven suspension tests. Both builds
pass all 34 default exact-apple-inputs tests. The dependent exercises
Loaded and Faults through its suspended reply and worker paths.

The ignored dependent wake test fails in both builds. Its reference
annotation awaits a wake entry that does not post a legacy interval
while suspended. The separate probe requires the same failing case
and diagnostic and is excluded from passing totals.

~~~
tests::suspension_wake::legacy_wake_refusal_does_not_leave_a_stale_interval
first resumed read advanced 6 ms; next run Accepted
apple/inputs/suspension_wake_tests.rs:120:5:
assertion `left == right` failed
  left: (6.0, Accepted)
 right: (17.0, Idle)
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 34 filtered out
~~~

## Evidence limits

The per-case trace corpus is native integration evidence. It does not
replay every callback, large plan and allocation check inside Pilot.
The direct K vectors are smaller. Fault-table vectors project selection
through distinguishable answers. The transport integration exercises
the original actions. A class tag in a wire vector does not compare
every byte of diagnostic text. The adapter materializes public Rust
objects and uses std. Standalone wasm exercises K, with no Rust engine
linked. A single packed loan must fit the u32 slice ABI. Raw session
tables must originate from initialization and be preserved across calls.
These limits matter to any proposal to replace the shipping loader.

## Dependencies and authoring

All vendored K files were compared byte-for-byte with the coordinated
checkout at a4758abd, using base snapshot 003. Base supplies digest,
Unicode decoding, validation, comparison and whitespace. Snapshot 003
replaced a local whitespace predicate. Model and engine/api supply
verdict semantics. The launch join uses location, route and num. Plan
types and range operations are unmodified. Files outside modules and
launch_modules are snapshots, excluded from compiled coverage.
The same base file appears in both libraries, so launch uses a distinct
native symbol prefix. The location join needs tab expansion to two
spaces because of the provider indentation. The compiler's scalar
record import support does not yet cover private record results,
boolean fields and joined provider internals. No dependent compiler
changes are required.

Local helpers include cache-specific trimming, case-insensitive header
comparison, saturating time arithmetic, URL resolution, length framing,
response packing, row evaluation, JSON quoting and the loan-based
session tables. JSON is emitted directly from already evaluated named
terms, preserving the reference's omission and sorting rules.
The key pool uses linear lookup, waiter selection scans slots, and
the ready queue shifts entries. Eviction uses constant-time links.
These choices keep the state explicit but can increase total work at
high concurrency. Key metadata for published generations can grow
even when the byte cap holds.

## Friction and corrected failures

The first offline Cargo build reported `failed to get ibex-bc`. A single
fetch filled the missing dependency. Subsequent builds were offline and
locked. An early integration run reported the following failures.

~~~
sim_tests::deterministic_fault_simulation_holds_paired_invariants
called `Result::unwrap()` on an `Err` value: BoundsTrap
tests::seeded_late_completion_is_delivered
cancel must abort exactly once
test result: FAILED. 70 passed; 2 failed
~~~

Growing one loan had shrunk a different live slab. Growth now keeps the
larger size. The late-reply seed emitted two aborts. Detaching the cancelled
ticket in that test mode restored exactly one abort. An earlier fault
vector misclassified two parked answers as waiting. The generator now
records parked output separately on each subsequent settlement. Observer
comparison exposed a missing debug assertion for unannounced suspension.
The test allowed both outcomes. The adapter now checks the K verdict and
matches Rust's debug assertion after retirement. Status zero and transport
failure also needed separate representations.

A first mutation anchor produced `AssertionError: or c==95 or c==126`
because the location provider contained the same suffix. The anchor
now selects the loader branch alone. The payload loan test hit
`[LSR1003] aliasing conflict on s` after a borrowed prefix comparison.
It now checks each byte directly before corrupting the offset.
The original cancellation replay passed laser test but wasm reported
`error: wasm32 Lean certify gate failed (1432/2355 sites Lean-certified)`.
Expanding the two bounded test loops into eight guarded steps apiece
preserved the inputs and expected observations and passed both builds.
The lane's BLOCKERS.md has compiler probes and diagnostics.

## Baseline

The workload is 4,096 calls per sample to the eight-byte SHA-256 prefix
of a 1,024-byte input. Rust is optimized with thin LTO. K uses the
release binding and clang -O3 with FP contraction disabled. The order
alternates. All twelve pairs have equal checksums. After two warm-up
pairs the medians are 29.04 ms in Rust and 34.42 ms in K. The median
paired K/Rust ratio is 1.189. Independent single-arm processes reported
peak RSS of 2,148 KiB and 2,208 KiB respectively via Linux VmHWM.
The two peaks are repeated in oracle/bench.csv for convenience. They
include process overhead. Clang reports 56 bytes of static stack in
the K prefix entry point and 344 in base SHA-256. These are individual
frame estimates. This shared-machine digest sample says
nothing about end-to-end pump or plan performance.
