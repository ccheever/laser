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

Five source files have K owners for their loader behavior. They are
cache.rs, lib.rs, loaded.rs, core.rs and faults.rs. The adapter supplies
physical storage, typed observations and engine callbacks. Refusal
history lives in K arrays of positions, tickets, verdicts and URL bytes.
Each shared exchange retains a K-written four-word cell, including its
session identity and terminal verdict. Fault actions lower to records
of a tag, answer index or status and a span into the input loan. The
fault queue keeps opaque slots for the original engine buffers. K
chooses the lifetime, ordering, cancellation, copy or move, failure
kind and message. Rust preserves Rc identity and buffer addresses and
supplies Debug spelling for quoted strings and header tuples.

Two source files remain partial even with passing integration.

* launch.rs and exls.rs need the full plan provider. The local stand-in
  in plan.lsrk checks the pinned EXPL magic, version and format digest.
  It accepts dependency observations, bounds the row range, selects
  guards, filters eligible pre-URL rows, and drives publication. The two
  external operations in the adapter are Plan::decode and
  LaunchSet::derive. Their providers in plan/build/codec.rs and
  plan/src/launch_set.rs are still untouched in the plan coverage at
  ff3c572c6. The projection copies typed fields and edges. A successful
  standalone invocation starting from only arbitrary encoded plan bytes
  still needs those providers. K independently owns the EXLS wire
  contract, SHA-256, URL admission, location and route selection, term
  evaluation, percent expansion, sorted JSON and GraphQL serialization.
  K writes EXLS diagnostics including the decimal and hexadecimal values.

The adapter bypasses the seven original source modules' implementations.
The overlay keeps public declarations, constants and tests. The generated
bindings are the only unsafe exception in the loader library. The
test-only Rust observations for groups and the ready queue support two
tests that corrupt a private view deliberately. The live scheduler reads
the K tables. K checks both the observed view and the live tables.
It returns the reason and offending ID for the adapter to report. Test
mutations selected by Rust's private Seed enum use one-based ordinals
and are disabled by zero in ordinary calls. These controls are separate
from the independent edits applied by check.sh.

## Differential and integration evidence

The Rust oracle links the pinned exact-loader using offline locked Cargo
with rustc 1.100.1. The check compares the Rust reference with the
committed per-case trace digests before writing the new evidence.
The full archive check used 17425c2a8. After adding focused cases for
route fallback, resource errors and manifest limits, the expanded
boundary suite ran separately from an archive of b1c7f69ff. The two
exports have identical production K, adapter and integration code.
For the portability check each export from git archive ran outside the
repository with LANE and LANE_ROOT unset. The K-only invocation also
removed RUST_TREE. Both use environment-supplied tools, a separate
build directory and byte comparisons with the original archive. Linux
x86-64 was available here. The Darwin arm64 branch was not executed.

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
| Private loan, dispatch, token, diagnostic and history checks | 6 |
| Launch rows | 10 |
| Loader route boundaries | 3 |
| Vendored location policy and route geometry | 2 |

All 280 pass optimized native, forced ASan/UBSan, Pilot and wasm32 in
Node. 269 are Rust-derived comparisons, nine are private checks and two
are upstream. The production builds and test builds use Lean. The
loader has 982 approved and 893 residual sites per target. The launch
join has 3,893 approved and 789 residual sites per target. The
residual counts in evidence.json are retained runtime checks. They do
not represent a proof of all application invariants.

All 17 independent K mutations were rejected by a failing test. They
cover the freshness boundary, duplicate completion, clock, pruning,
fault timing and counts, URL policy, manifest row count, digest offset
and input, last-waiter abort, packed length, drive progress, retained
URL offsets, plan termination, escaping and guard purity. Rejection
requires a nonzero failure count from the three-arm runner. A compile
failure is insufficient.

The separate kmutate sweep on compiler 378c10b8 used one trial
copy per change. Each invocation joined the live K declarations reached
from a focused suite, built wasm32 with Lean and compared the test
exports with fixed vectors. It covered all 14 local implementation files
including launch, top, plan and EXLS. The records in types.lsrk gave
zero possible mutations. The final sweep seeded 483 changes, rejected
476 and timed out on none. The seven survivors are recorded in
mutation-survivors.tsv, with counts by file in mutation-results.tsv.
The extra launch cases exercise ancestor guards, parameter lookup,
unselected branches, nonfinite numbers, JSON quoting and malformed
placeholders. Plan cases cover all control operations and both sides of
row, header and body limits. The URL cases exercise default ports, bracketed hosts, nested relative
paths and the two-slash boundary. Private tests check queue compaction,
mixed history positions, stale revalidation, undersized output loans
and corrupted bookkeeping. The EXLS harness expands a fixture marker
into 65,537 bytes of static data so the size checks can run above and
at the wire cap without exhausting the wasm stack.
The focused run makes 270 test invocations,
including repeated checks. These are supplementary to the 280 tests
above. The sweep samples up to 40 faults per file and does not measure
vendored providers or the Rust plan implementation.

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

The observed run inserts an atomic first-entry marker in each local K
function in the generated C. The check compares the emitted function
names with declarations in the 14 local files and requires an entry
for each function. The unmodified suites link the original libraries
after the observer is removed. A separate public-API example compares
29 diagnostics including malformed binary fields, simultaneous errors,
empty prefixes and zero counts. K-only tests cover internal loan
refusals and lengths above 32 bits without allocating 4 GiB.

The per-case trace corpus is native integration evidence. It does not
replay every callback, large plan and allocation check inside Pilot.
The direct K vectors are smaller. Fault-table vectors project selection
through distinguishable answers. The transport integration exercises
the original actions. A class tag in a wire vector does not compare
every byte of diagnostic text. The adapter materializes public Rust
objects and uses std. Standalone wasm exercises K, with no Rust engine
linked. A single packed loan must fit the u32 slice ABI.
Generated bindings use checked conversions. K checks the wide EXLS
lengths before narrowing. A valid encoded row has at most 34 u16-sized
strings and 32,768 body bytes. Eight such rows and the header fit a
u32 even before the separate 65,536-byte wire cap is applied. Raw session
tables must originate from initialization and be preserved across calls.
These limits matter to any proposal to replace the shipping loader.

## Dependencies and authoring

The initial vendored files came from a4758abd,
using base snapshot 003. At ff3c572c6 the loader still uses that
digest implementation. The other files listed in modules and
launch_modules agree with their providers byte for byte. The route update from 8207923da
already preserves the three loop invariants on indexed conditions.
The join uses those files directly and includes route/geometry.lsrk, which declares
route_regular. A 599/600 width test covers the missing call and
additional tests check the serializer depth and overlapping routes. Base supplies digest,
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

The first focused routing fixture exhausted the unoptimized wasm
stack with two 4,096-word arrays. With 1,856 words each, it has room
for both successful routes. Separate 16- and 32-word loans exercise
the retry and minimum-capacity paths. A rejected domain value fails
canonicalization before router fallback. The focused case expects
suppression there.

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
pairs the medians are 54.59 ms in Rust and 64.59 ms in K. The median
paired K/Rust ratio is 1.177. Independent single-arm processes reported
peak RSS of 1,920 KiB and 2,048 KiB respectively via getrusage.
On Darwin the probe converts bytes to KiB.
The two peaks are repeated in oracle/bench.csv for convenience. They
include process overhead. Clang reports 56 bytes of static stack in
the K prefix entry point and 344 in base SHA-256. These are individual
frame estimates. This shared-machine digest sample says
nothing about end-to-end pump or plan performance.
