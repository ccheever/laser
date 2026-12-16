# Worker evidence

The first executable slice ports the kept pool and thread joins. The K pool
owns the live half-open ticket range, pending start, seven-worker cap,
unfinished work count, one-batch fallback, close and rejoin policy. The
native side stores opaque closures at the positions issued by K. Moving a
closure out leaves a hole. A new range starting at zero releases spent slots.
The OS alone arbitrates which thread acquires the queue lock. The K calls
execute under that lock. No lock is held while running user work, dropping
a canceled closure or joining a thread.

The first nine original Rust cases passed in both hosts, including the
thread-local destructor barrier, interrupted close, panic containment,
asking thread taking work from a warming worker, and both start refusals.
A tenth test harvests 387 deterministic batch observations and 16 join
schedules with a blocked thread. The replay compares final counters after
each batch step. It cannot assert a particular OS interleaving. The K-only
guards also exercise interrupted or stale completions and active workers.

All 28 replay tests passed on optimized native, sanitizer native and Pilot.
One first-pass mutation let a successful spawn arrive without a pending
request. A new guard sends both spawn outcomes out of order. The rerun
refused all 40 changes per file. The worker adapter retains native calls,
clock reads, condition variables, panic isolation and conversion into the
Rust error types. No live dependent execution is claimed.

An early combined run saw the newly reserved workers directory before its
checker was installed and stopped with “workers: missing workers/check.sh”.
The group now has a checker. A first mutation parser used an escaped tab
as a delimiter and stopped with a TypeError. The corrected run reads the
tab-separated results and verifies every individual outcome.

## The saved driver cache

The K owner borrows the matching payload only after the size, magic, digest,
key and driver header pass, in that order. It calls the unchanged manifest
SHA-256 and base radix formatter. The diagnostic table follows the debug
names of the ash VkResult values in the lockfile. Unknown codes include
their sign even for the minimum i32. The host performs metadata and
bounded reads from the same handle. K issues a separate one-byte probe at
the exact limit and owns the retry and refusal paths.

The four original Rust cache tests passed on both implementations. Two
supplemental tests captured 437 cases and compared a million seeded
seal/open pairs with the pinned Rust implementation. The native tests
pass a real oversized allocation. The K replay tests its size guard
separately to avoid a 64 MiB literal in the interpreter. It checks every
truncation and one-bit change in a representative envelope, resealed
mismatched headers, digest block edges, result spelling and the complete
refusal bytes. Of the 80 cache mutations two equivalent comparisons
survived. Both initially stopped the check and are recorded in
[the exceptions table](mutation-survivors.tsv). All others were refused.

## Initial launch and pipeline experiments

The oracle compiles the original warm.rs and ffi/pipelines.rs, adding
read-only accessors in scratch. It records exact request and release order
against a scripted driver, including legacy pass creation, both shader
modules, layout refusal, opening cold, registering a run in increments,
deadlines, partial pipeline cleanup and sticky device loss. It compares
the native K results first, then replays the saved observations through
all three builds. The host test doubles are confined to oracle and never
enter the joined library. They perform no live driver calls.

The first comparison failed on layout refusal. K requested vertex,
fragment and layout, then released fragment before vertex. The Rust
array had finished construction and dropped its two elements in order.
The new cleanup releases vertex, fragment, then the pass. The mutation
runs subsequently exposed missing out-of-order tests, including registering
during a module request, sending an unknown opcode after shutdown and
releasing a pipeline the device had never received. Testing a dealt loss
after a real loss had also hidden a broken sticky flag. Each set of deals
now starts with a fresh compiler. Both real and scripted loss paths have
to set their own flag.

This first experiment omitted the live queue, native driver, telemetry
probes and GPU pixel readback. Timing and turn policy still ran in Rust
at this stage. The compiler follow-up below moves them to K. The two integration suites in pool_tests
and launch_tests depend on a real device, registered shaders, frame replies
and a qualified driver. None of their cases is counted as replayed.

The extended run covers both complete shader word arrays plus two distinct
28-word job descriptors. Job vectors include both stage names, native
module, layout and optional pass handles, and every field of the pipeline
description. The K-only test sends handles wider than u32. Explicit warm
after a cold open, a join answer without a request, and a completion with
the wrong phase each distinguish faults found in the expanded campaign.
An early return is also seeded independently in each of the twelve binding
entries reached by the paired native tests. It must make that test fail.

The supplemental file comparison passes thirteen scripted readers at six
limits each through the original read_within and the adapter. Both the
returned bytes or error string and the unread tail must match. The cases
cover interruptions and OS errors during body and probe reads, a short
body and an explicit unexpected EOF. The 78 native comparisons supplement
the 437 cache vectors. A separate K guard verifies the accepted count
after repeated interruptions and rejects a stale probe completion.

## Separate check of the uninstrumented archive

After the 006 refresh I compiled the generated vulkan.rs bindings with
the joined static library as worker_bridge. I used that library in the
same cache and pipeline harnesses without the early-return injection.
All 12 cache and launch tests and one pipeline test passed. The resulting
437 cache, 196 launch and 159 pipeline rows matched the committed files
byte for byte. This extra run used the same inputs as the regular suite
and contributes no new vectors or test cases. The default combined check
uses the joined archive in the thread suite and the instrumented worker
archive in the other comparisons.

## Worker follow-up

The existing end-to-end slice, cache reader and scripted compiler comparisons
are the starting point. The next comparison uses the same inputs through
real Rust-facing adapters, including a second end after a collected pool.
For a baseline, measure seven alternating optimized Rust and K runs of
the same cache envelope seal and open sequence. Check all returned bytes
and record elapsed nanoseconds and process peak resident memory. Neither
time nor resident size is a replacement gate in this lane.

The original Linux library build failed with E0609 for warmed and live.
The added test accessor now has cfg(test), preserving the production
build. The regression test for recovery failed on all three builds
before allowing a repeated end and a transfer after collection. The
updated capture matched 212 launch rows, including a second successful
join in all 16 registration schedules. The K-only replay passed 120
tests per build. The original seven samples showed enough
host noise to reverse the timing order. The memory reading is VmHWM
for the whole fresh process and includes the harness.

## Compiler handoff and telemetry

The standalone compiler owner uses the published prepared, context,
native result and compile-turn modules. It reserves a job and, for
probes, a log row before a call. It can retract the first reservation
if the second fails. Completion order can differ from dispatch order.
The K log stores a completed prefix and a suffix of reservations.
A returning call swaps its reservation to the front of the suffix and
publishes the measured duration, thread identity, overlap and CPUs.
The job arena can immediately reuse its last slot. Only the test log
and the script of warming deals grow over a generation.

The meter oracle calls the original Calls::begin and Calls::end with
40 orders of one through eight calls. It captures 180 observations.
Controlled elapsed times exceed 32 bits. The 44 K tests also exercise
storage refusal, stale tickets, injected results and turn guards. All
passed on the three builds. The separate native session sweep initially
accepted eight initial field changes. The test-only inspection now
reads every field before any call. The rerun rejected all 40 mutations.

The new adapters reproduced 212 launch rows and 159 pipeline rows using
the same scripted driver as the Rust reference. A development run built
the old library while the new tests were being added. Its two failures
were test_gv_workers_registration_and_sticky_loss and
test_gv_workers_device_drop. A fresh build passed all 122 tests.
The native compiler and adapter use opaque hardware and thread handles.
The K compiler owns the order and identity of pending jobs, the test
log, and the decision to wait, signal, transfer or release.

## Whole-library trial

The paired release run on Linux compiled all five replacement files and
executed the unmodified tests. On each side 166 passed and 11 were
ignored. Both failed the ASTC test at instance creation with
ERROR_LAYER_NOT_PRESENT. The overlay entered seven K functions in those
suites. Both corpus builds stopped at bake_corpus.rs:37 before either
worker suite could run. The separate compiler comparison sets the corpus
configuration only for its two Rust harness binaries to expose the
original probe accessors. It does not build the corpus or count those
harnesses as device tests.

The full build caught a missing conditional on the adapter's tracked
warmth impl. The Linux non-test configuration reported E0277 because
AtomicUsize implements Warmth only with pacing or test support. Matching
the reference gate fixed both errors. Race review also found that the
final warming count could have become visible before its loss flag.
The final counter transition and completion publication now use the
same lock. The lock is dropped for every partial pipeline destruction.

Two injected changes survived the compiler sweep when a log reservation
had no matching ticket. A private-state test now breaks that correspondence
and requires refusal without consumption. The warm sweep admitted a second
open with a pass pending. The new guard requires rejection during assembly
and after collection. Frame nanoseconds convert to milliseconds inside K
including rounding on either side of the high-bit boundary.

## Differential results after the handoff

The final comparison replayed 1,391 observations. It included 387 batch
steps, 16 joins, 437 cache cases, 212 launch rows, 159 pipeline rows and
180 completion observations. All 124 portable worker and 46 compiler
tests passed on native O3, native ASan/UBSan, Pilot and wasm32. The
portable native archive had 634 of 714 sites approved by Lean, with 80
residual. Owner mode built with Lean without a site count. The two
wasm32 test builds had 2,369 of 2,487 and 424 of 447 sites approved.

The last pipeline survivor permitted a partial destroy acknowledgment
in the wrong phase or with an empty release list. Separate tests now
reject both combinations. The four changed sources refused 160 of 160
seeded changes on the lane pin. Per the compiler update, the unchanged
pool, join, cache and diagnostic inputs kept the original fingerprinted
campaigns and their original compiler identities. Those refused 158 of
160. Both equivalent comparisons are in mutation-survivors.tsv. Each
of 12 binding bypasses returned a successful default value and caused
its target test to fail. The compiler session has its own native owner
mutation harness including inspection of initialized fields.

The Rust harness also exercises concurrent warming and frame work in
both implementations. The two threads enter the simulated driver
together, report overlap counts of one and two, and release both
pipelines. Six additional schedules check first and second turns.
These checks do not establish device behavior or scheduler fairness.
The mutex protects a single generated session with no callbacks or
borrowed handles. Its Rust wrapper has a local unsafe Send impl because
the generated session stores a raw pointer. Revisit that safety argument
if the session gains any thread-affine data or a callback route.

Both Linux release census runs passed 34 cases with 13 ignored. They
made no observed worker calls. Running game_shader_parity explicitly
exposed a missing spirv-val executable in both trees. The corpus
build stopped before any of the 11 pool or 15 launch tests ran. The
scripted driver captures only the corresponding worker operations.
Frame submission, pixel checks and replacement on a real lost device
remain unverified. No new local dependency port was needed. Cached
envelopes use the lead's unchanged manifest hash and base 006 radix
providers. The local unsigned time conversion in compiler.lsrk keeps a
sticky low bit for values outside the signed conversion domain.

The first seven baseline pairs measured 2,048 seal and open
operations on 4,096-byte payloads. Median elapsed time was 220.99 ms
for Rust and 154.50 ms for K. Median process peak RSS was 3,052 KiB
and 3,048 KiB respectively. Startup, allocator effects and competing
host activity limit the value of the comparison. These samples say
nothing about actual Vulkan compile performance.

## Joined archive rerun

The lead's joined check ran from a scratch copy. The first staging
omitted the base snapshots and failed with "missing published base
snapshots". Copying the published snapshots at the expected relative
path fixed the setup. The runner built the native and wasm32 joint
archives, matched 785 render results and verified 31 shared tests in
30 modules on the four targets. I also compiled the unmodified generated
joint binding with the separate compiler module and linked both archives.
All 12 thread tests, 12 cache and launch tests, three pipeline and
meter tests, one launch adapter test and two pipeline adapter tests
passed. The five trace files matched byte for byte. This supplemental
run uses the same captures as the worker check and adds no new cases.

## Update 7 follow-up

After merging the integration branch, the unedited full check on
3214567e produced byte-identical evidence. I tried launch_tests.rs
first, separately filtering corpus::launch_tests::. The 15 tests
(775 lines) stay Rust oracle inputs. They require the corpus fixture
build even for the injected-test policy check which has no device
of its own. Cargo exited 101 in bake_corpus.rs:37 before any case
ran. The minimal K diagnostic reader in repro/corpus.lsrk returned
1 on that log. The missing program is the pinned SPIR-V validator.
The launch harness alone cannot establish reference pixel equality.

The separate corpus::pool_tests:: run (11 cases, 566 lines) gave
the same Cargo exit 101 and K diagnostic 1. Its frame setup opens a
Vulkan device with the baked shaders. The test-owned closures capture
live handles and channels. They remain in the Rust oracle as required
by PLAN.md. No stored K callback or shared record is missing for this
row. The production compiler owner already retains its jobs and
completion log in K arenas.

## Registration at the native integer boundary

The old adapter reduced a usize to i32::MAX. With one entry already
registered, adding usize::MAX then crossed the threshold even where the
release Rust count wrapped to zero. gv_launch_register now checks the
full native count and maximum in K. Overflow leaves the previous count
intact. Only that outcome invokes the host's built-in addition overflow
behavior. If it returns, K resumes with wrapping permitted and computes
the wrapped count. The adapter never tests debug_assertions.

The new runner builds the original and replacement Launch with all
four combinations of overflow-checks and debug-assertions. Each pair
matched on 60 inputs including the sixteen follow-up registrations.
Both checked builds caught five matching panics and both unchecked
builds wrapped. An initial sweep missed the short-loan overflow path
and changed a narrowing comparison at a value already clamped to
itself. The narrowing boundary now uses the true signed width and
tests it directly. All 40 changes were refused on rerun.

## Cache loan boundaries

A saved envelope can arrive as a borrowed slice larger than u32::MAX.
The old adapter asked the generated slice binding to narrow the length
before K could issue the ordinary oversized refusal. It now calls
gv_cache_length first with the native byte count. Successful length
checks still require the complete digest, identity and header check.
The device's save path limits the driver allocation to the envelope
room before the crate-private seal call. A Linux test lends a read-only
anonymous mapping at 2^32 minus one, exactly 2^32, one byte over and
72 bytes over. All four refusals matched the original. The development
sample also compared 4,096 generated file reads with the unmodified
read_within, alongside seal and open, and 78 scripted fault cases.

## Pipeline handoff after publication of the shared modules

The worker ledger already listed pipelines.rs as complete at rung 2.
Review found that Made still retained a raw pipeline and the six-word
release state across Rust calls. K now reserves product storage before
driver entry and retains the result until the owner claims it. The
published GvPreparedJob preserves the ticket and handle. GvNativeOutcome
records Point::Pipeline and the native error before any destruction of
partial results. The mutex is released for driver work and cleanup.
The Rust guard carries the Arc and a ticket. It takes the ticket once
on drop or transfer, then applies the returned release operation.
A stale or repeated reply returns an out-of-range i64 status distinct
from all i32 driver codes. The warming loss cell uses gv_context_observe,
which only treats device loss as sticky here. A timeout is a different
result for this call. The same compiler session uses gv_compile_turn_return
to decide whether the first guard must signal or a second call must wait.

I added tests for a failed product allocation after the active job and
the optional call-log row were reserved. Four initial mutations survived.
A constrained product arena and exhausted ticket test caught three.
The fourth removed a prior log record when an unprobed reservation failed.
The last test keeps a record live during the failure. Both final campaigns
refused every sampled fault. The production arena remains unrestricted.

The flow tests enumerate generated calls used in the five adapter files.
For each entry a stock process supplies the answer. A control bypasses the
adapter. A second runs it with a changed result or state transition, then
replaces its observation with the stock answer. The checker requires a
completed call and a visible difference under the same change without
replacement. The first challenge for begin changed the recorded warmth
of a successful handle and caused an invalid release. That panic could
not count. An unsuccessful frame call exercises the same call recording
without a handle and makes the challenge observable without a panic.

The cache mutation fingerprint now covers the exact linked prefix, the
original compiler pin and the lead's source, test and vector signature.
The prefix matches the historical campaign byte for byte. The radix
file matches both 006 and the latest 007. The checker resolves the
latest snapshot by content. The new comparison and owner campaigns
retain their own pins and test input digests.

## Warm tasks through collection

The previous worker closure retained a decoded Prepared including
stage vectors and names. The new closure holds the compiler and one
ticket. K allocates a GvPreparedJob in a per-compiler pending arena.
Its layout and stages refer to a parallel private K table of borrowed
module and layout identities. Only the generation owns the Vulkan
objects. The job and module rows are removed together before invoking
the native compiler or when the host drops a refused task. Moving
the last row repairs both indices. The warm job then enters the same
compiler owner as frame work, including native outcomes, per-thread
probes, batch controls and sticky context loss.

The queue tests include two allocation refusals, duplicate and stale
tickets, a short loan, cancellation, out-of-order removal and handles
larger than 32 bits. The launch comparison uses a synchronous host.
An additional test sends half of 64 pending jobs to another thread in
reverse order while canceling the other half. It checks all four handle
words and rejects all 64 spent tickets. The mutex belongs to the actual
pipeline adapter in this test. The first challenge fixture accidentally
emitted a pass marker in the ordinary launch comparison, producing
[2, 3, 4, 100, 5] where Rust recorded [2, 3, 4, 5]. Restricting that
extra observation to the two queue probes restored the original
212-row capture byte for byte.

## Verification after both handoffs

The pipeline commit passed the differential check with 172 K tests
and 33 adapter entries. The warm queue added one test and two entries.
All 173 tests passed on native O3, native ASan/UBSan, Pilot and wasm32.
The 1,391 observations still match. Each of the 35 final probes rejected
a skip and a substitution with the Rust result. The 12 earlier bypass
controls also failed as expected. The full cache run matched one million
seal/open pairs and one million reads with 78 additional reader faults.
Registration matched on all 240 profile and input combinations.

A fresh scratch copy of the merged Vulkan tree passed the lead's joined
build and all 31 shared tests on the four targets. Lean approved 1,485
of 1,797 sites in the combined native library. With the uninstrumented
generated binding and the worker owner linked separately, 12 thread
tests, 13 cache and launch tests, three pipeline and meter tests, one
launch adapter test and three pipeline adapter tests passed. The five
captures matched. These tests exercise scripted driver behavior. They
do not qualify live-device operation.

The final check refused 240 of 240 mutations across the six changed
units. The four historical units had 158 refusals and two equivalent
changes. Both Linux trees returned the same layer and validator
diagnostics. The overlay reached eight worker entries in Vulkan and
none in the default dependent run. Neither requested source row moved
above rung 2. Both corpus rows remain at rung 0.

The first refresh of the baseline stopped while writing the bridge
log with "OSError: [Errno 28] No space left on device". After removing
superseded scratch executables, the seven cache pairs in
the pre-audit baseline gave median times of 376.56 ms for Rust
and 632.01 ms for K. Median process peak RSS was 3,076 KiB for Rust
and 3,052 KiB for K. This workload includes the native length check.

## Audit follow-up

The clean Linux clone used the same compiler as the Darwin review.
The first attempt at a hard-linked local clone crossed filesystems
and failed with "Invalid cross-device link". A shared local clone with
an independent sparse checkout worked. Its first build caught a missing
hashlib import in the revised snapshot check. I restored the import
and restarted from a clean checkout. The K-only run used a nonexistent
RUST_TREE and empty, separate build and compiler cache directories.

The retry regression failed on all three native test arms. The later
attempt inherited the previous kit failure. Only the compiler knows
whether a pipeline call lost the device. Clearing the launch bit after
the pending and closing checks preserves that distinction. Two extra
Rust captures cover the successful retry and the persistent compiler
loss. The total is 214 launch observations and 1,393 overall.

The first alternative for testing product reservation failure tried to
assign a new arena to the owner. The compiler rejected it with LSR1005,
"cannot overwrite an owned binding, move into a fresh binding". The
production begin and a dedicated refusal test now call one reservation
helper. A local arena in the test supplies a finite byte budget. The
default product arena in the owner stays unbounded. The growth probe
holds 1,025 live results and checks every handle twice. A control that
restored the earlier 1,024-byte budget failed on ticket 11 at growth.in:8.

The updated combined checker initially reported four workers units
missing from join.txt. Those units form the standalone native compiler.
I moved them into owner/ so each top-level production file participates
in the portable join. With that corrected the current combined checker
stopped at another group's manifest. The exact diagnostic follows.

    admission/join.txt omits ['admission/image.lsrk', 'admission/maps.lsrk', 'admission/property.lsrk', 'admission/select.lsrk', 'admission/stream.lsrk']

The current 31 shared tests ran independently on all four targets. For
a separate compatibility check I exported the lead and other groups at
5650b60823 and the updated workers at cb6871ea4b. The joined native
archive had 1,486 of 1,798 sites approved and the wasm32 examples
matched. The uninstrumented archive plus the current worker owner
passed 12 thread, 13 cache and launch, three pipeline and meter, one
launch adapter and four pipeline adapter tests. All capture comparisons
matched. This result applies only to the stated combination.

The clean-clone differential check returned zero. Stock and overlay
each had 166 passing Vulkan tests, one missing-layer failure and 11
ignored tests. The dependent passed 34 and ignored 13. Its explicit
parity test and both corpus builds lacked the pinned validator.
All ten mutation records passed the input checks on 3214567e. An
independent negative check changed the pin in each record and all ten
failed validation. The repository check also passed.

The audit refresh of [baseline.json](baseline.json) includes seven
pairs for 2,048 operations on 4,096-byte payloads. Median seal/open
time was 242.19 ms for Rust and 299.48 ms for K. Process peak RSS medians
were 3,088 KiB for both. The shared host remains noisy.
