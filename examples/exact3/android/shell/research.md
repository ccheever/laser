# Android shell study

## Independent audit on compiler 3214567e49

The earlier Update 7 archive below records the pre-audit measurements.
The current sample and commands are in [evidence.json](evidence.json).
See [the review response](AUDIT-RESPONSE.md) for the individual faults.

### Clean archive at 67c16e5ead

The K-only, full and benchmark gates passed from an archive containing
the crate and base snapshots. The 122 crate files and 149 base files
kept the same hashes after each stage. The K-only run had no RUST_TREE.
Lean approved 546 sites, left 540 residual and emitted 532 checks.
The 23 harvested groups matched the committed corpus. All 73 groups
passed in each of native-o3, native-asan-ubsan, Pilot and WebAssembly.
The host hypot comparison matched for all 80 pairs.

The gate rejected 183 directed faults. For each edit in
[the directed cases](oracle/faults.tsv), faults() in oracle/check.py
calls wasm_test() in oracle/replay.py. That helper directly invokes
`laser build mutant.lsrk --target=wasm32 --lean --dev -o test.wasm --json`
and `node oracle/wasm.js test.wasm mutant.lsrk`. The evidence counts
the refusals separately from the commands run through the main driver.
Each of the nine additional reviewer changes also failed in WebAssembly.

The unmodified shell and dependent suites matched by name with 242
and 80 passes respectively. All 136 required runtime bindings were
observed. The supplementary Darwin thermal fixture passed 30 tests.
Generated comparisons comprised five million direct K cases, three
million public view calls, three million JNI calls, one million queue
operations and one million distance decisions. All 16 stock-answer
controls and the nine per-caller stream perturbations were detected.

The [nine paired samples](oracle/bench-r3.csv) agreed on checksum.
Median time per million wall_at calls was 0.418 ms for Rust and
0.866 ms through the K ABI. The second Rust control measured 0.418 ms.
Both carriers occupy 16 bytes and neither loop allocates. Individual
times vary substantially on the shared machine.

### What an adapter test establishes

A trace can show that K ran even when the caller discarded its answer.
A10 called the projection binding and then ran the pinned Rust body.
Both that edit and the same substitution for valid_extent passed the
old public check. Changing the reply after the ABI returns exposes
both errors. A validity flag can be ignored independently of any one
destination word. The new probes test both directions of the flag and
compare all nine words, including floating-point payloads by bits.
Two isolated edits ignored just the flag or just the first pixel.
Each hit the corresponding changed-result assertion. The clock probe
uses distinct fake readings for the three host clocks to expose wrong
requests even on Darwin. The JNI controls test each caller separately.

The normal Exact3 profiles both check overflow. With checks explicitly
disabled, a timestamp one nanosecond past u64::MAX should wrap to zero
and a held button released with usize::MAX spare should be refused.
Both previously panicked. The checked result in the first word remains
unchanged on failure. A second u64 now carries the wrapped time. Tests
independently toggle overflow checks and debug assertions and compare
continued use of the device table after a panic or a refusal.

### Sparse gamepad directory

Each branch borrows four u64 words for 256 occupancy bits. K edits the
bit, determines the required backing length and signals release when
the last bit clears. An ordered scan stops at 256. The final leaf can
hold 256 sorted device and mask pairs plus two header words. The new
tests exercise every bitmap word as the last occupied word, an empty
and a short loan, the 63 to 64 transition, the last legal child, the
first illegal one, and a fully emptied directory used again after a
snapshot. The host still supplies the Vec backing and copy-on-write
Arc pins. An index into a borrowed array cannot preserve the lifetime
of a shared snapshot across a call.

### Reproducibility

An executable Metal launcher did not establish that the compiler
component was installed. A real compilation and library link now
precede Cargo. A stub that succeeded at discovery failed this check.
The sample driver now derives its key from the compiler, complete
vendor tree, shared declarations, replay tooling and selected program
for each implementation. Repeating the audit on the current compiler
removed the 21 older module results. After the clock and directory
edits, renewal selected only those two modules across two invocations.
All 16 remaining survivors have a reason in the equivalence table.

## Launch clocks

The sign plus the low word distinguishes all differences of two u64
readings. Rust narrows the final i128 sum modulo 2^64. The oracle includes
the original recreation fixture, runs both sampling strategies and probes
the extreme words and a deterministic sequence. The extra Darwin fixture exercises the host read sequence.
The Linux boot-clock test remains unavailable. The private request tests check order and conversion.

[Raw samples](oracle/bench.csv) cover one million wall_at calls in
alternating order, with a second Rust pass as noise control. Checksums
matched. Rust took 0.384–0.393 ms, K through the ABI 0.794–0.831 ms.
Both carriers occupy 16 bytes and neither loop allocates. This measures
an inlined Rust operation against an external K call on one shared Mac.
It gives no integrated speed or memory result. Retain shipping Rust.

The first unconfigured stock unit run failed at JDK discovery (185 passed,
one failed). The first Laser test link failed because ld64.lld could not
read arm64e.x1 in SDK 27. The Apple linker resolves that incompatibility.
All 20 clock faults from kmutate were refused. Five directed changes
are also rerun by check.sh.

## View projection

The four-rectangle union and both pixel projections run in K. For a
positive extent n the exact acceptance interval for the f32 product
is [n − 0.5, n + 0.5). The oracle reads the original raw fixture and
compares every output word, including four independently maximized sides.
The unchanged integration sweep covers all 73,728 complementary extents.
A first 20-fault view sample missed malformed loans, overflow with
zero insets and rounding bounds. Private tests for those cases and a
separate interval predicate brought the rerun to 20 refused. The
output temporary is 36 bytes. No dynamic allocation is needed.

## Post and haptic queues

The normal text ring uses 136 u64 words including 128 timestamps. Host
slots hold validated Box<str> objects, so strings never cross a raw
UTF-8 boundary. K issues a transfer span and a notification flag.
The haptic ring uses 98 u32 words. A burst of 42 and wraparound drains
test all cue fields. Stock tests still check reentry outside the mutex.

The first wasm replay failed the Lean cutpoint gate in test_ash_post.
Factoring the timestamp verification and fill loops separately worked.
The first 16 post mutations missed five malformed operation or rearm
cases. All 16 were refused after adding private transition checks.
Testing density as part of projection alone missed zero versus the
smallest subnormal, since both can overflow projected coordinates.
A separate density check now distinguishes them.

## Input and lifecycle

Vendored base snapshot 006 roots and license unchanged for the libm
fallback. The harness compiles the original quantization operation twice,
one with only its platform hypot call changed to libm. It compares the
rank with the unmodified library and records the platform difference in
the evidence. The 65th bit of the fixed-point sum is the unsigned carry.
A two-word table header counts devices and bookings. Pairs are sorted
by K and only a new device can request more storage. The host lends
and grows the array and still owns shared settled-prefix lifetimes.
One of 16 sampled input faults accepted an exactly full new pair. An
exact-size loan probe closed that gap. The first adapter compile caught
a u32 to usize conversion in spare. The adapter now widens explicitly.

K buffers ordered pending lifecycle edges, dual stamps, refused losses
and overflow. A snapshot with a write can copy 270 u64 words. This
differs from Rust's linked pending chain. The applied prefix uses a 64-slot ring. K controls prefix movement and
the host retains one Arc pin per record for the original identity tests. Private
lifecycle cases include the original injected sticky loss bits. The
focus permutations are checked against the live stock crossing.

## JNI boundary and event decisions

The K table stores all four zero-terminated fields of each entry. The
harness checks each byte and the fingerprint against the public Rust
constants. The adapter materializes only those original constants at
build time, using the generated ABI. Runtime handler calls recompute
the fingerprint. K also supplies route tokens, orders attachment,
lookup and registration, and chooses the JNI result. The host executes
those requests with the real JVM in the dependent tests. The key vectors use the original event
double and decode macros. Axis probes check fallback reads and
disconnected sources. The private request tests cover canceled up,
single-pointer indexing and publication after completion. They do not
replace a device run.

## Window and pointer ownership

The K window state uses a fixed 34-word loan including completion
observations. K recycles one of four slots, arbitrates the first
request, tracks the staged and pending windows and emits oldest-first
release descriptors. The driver pins opaque owners and executes each
drop before signaling completion. Snapshot identity, helper closures,
atomic operations and synchronization primitives remain in Rust. K
checks the helper receipt, selects optimistic retries, schedules the
wake and offer, and retires the offer after obtaining its result.

K indexes the latest and farthest move banks directly and rewires
both directions on replacement or merge. Rust lends the 131 link
words, pins sample payloads and settled records by index, and lends
the separate K batch planner up to 32 actions. The oracle includes the original Moves code
and checks newest-first order after each operation. A short first
window build missed the Posted import still used in a closure signature
and by private queue tests. Restoring it fixed compilation.

## Thermal and diagnostic requests

K issues thermal query, revision check, publish and bounded retry
decisions. Unregister reports the first failure, doubles delay up to
1000 ms and stops on success or an already absent registration. The
diagnostic writer requests socket and pipe probes, duplication,
revalidation, nonblocking reopen, a single write and cleanup. The
renderer uses fields and number from base snapshot 006. The Rust
fixture compiles the original Diagnostic definition and line method
under test cfg. Eleven messages including signed and unsigned extremes
match byte for byte. The initial replay used the reserved name out
(LSR0002). Renaming the buffer to line fixed it. Protocol tests use
synthetic completions. The supplementary macOS build runs all 30 stock
thermal tests, with their original fake NDK symbols. The normal suite
keeps its native platform configuration. The supplementary fixture
uses real Darwin clocks and a local diagnostic sink. It exercises the
K request paths for both worker and parked frame. No Android device
or Linux signal and descriptor behavior is inferred from those tests.

The platform mutation at the 500 ms threshold is equivalent for every
delay, including an injected value exactly at the boundary. Both paths
write 1000 ms there. See mutation-survivors.tsv.

## Contact and holder indices

Each key reservation uses a triple of signed words for device, scan and
key code. A scan of zero selects logical key identity. Deletion moves
the last occupied triple into the hole. The bounded 193-word loan avoids
allocating a hash table, at the cost of linear search and copying a
larger block on shared writes. The private Rust oracle checks both the
post result and the held state. The holder table uses lower bound on
signed tokens. Host vector slots store WindowId and extent. Insertion
and removal can move the tail. A separate BTreeMap comparison checks
replacement, signed order and holes. K sorts and searches the tokens.

Batch planning borrows up to 32 pending actions. K credits all merges,
then gives first moves priority over optional history. The original
three test-only faults select matching faulty policies. The published
queue changes only after successful planning. The host still iterates
samples, lends payloads and retains settled records. Taking a mutable
subloan requires take_mut rather than take. The first form I tried
caused LSR0105 and cascading LSR1003 diagnostics.

The first build after restricting the boundary macro to Android failed
with “cannot find macro boundary in this scope” in the unmodified
handler tests. The macro is needed in test builds too. The host macro expands a K-supplied
ordered set of declaration fields and callback routes. Registration
failure vectors cover attachment, class lookup and method installation.

## Evidence and limitations

The stock host sweep used Cargo offline and locked. The original run
without a complete JDK printed “set JAVA_HOME to a JDK 17 or newer”.
The shell unit binary passed 185 and failed one. Boundary passed five
and failed 21. The dependent android_host binary passed 35 and failed
nine. With an installed JDK, the stock shell binaries passed 186, 26
and 30. The dependent binaries passed 19, 44, 3, 4 and 10. Zero-test
binaries are excluded from those totals.

The corpus has 23 harvested groups and 36 private groups. The latter
include malformed loans, callback sequencing, counter saturation and
the full-capacity boundaries. The generated native comparison uses
one million inputs each for keyboard, world keys, joystick axes, motion
and view facts. It compares claim calls, submissions, axis read order,
phase, device, timestamps, indices and raw output words. Inputs already
typed as Box<str> do not enter a separate text parser. Rust and K agree
on repeated takes and oversized tail returns with debug assertions
enabled and disabled, including the queue state after catching a panic.

The gate injects 153 directed changes. A separate ledger covers 837
kmutate changes in 21 local files. It samples 40 per file except clock,
which has 37 candidates. The 15 survivors are equivalent and justified
individually in mutation-survivors.tsv. The two sets overlap. The
default gate and audit mode rerun the samples on copies with the
committed corpus and require the recorded edits and verdicts to match.

Additional probes now distinguish device zero, an absent token removed
before the first entry, replacing the only move, a negative density,
and a single out-of-range coordinate in any of six positions. A mutant
that changed the binary search to an inclusive bound failed to terminate.
An empty loan catches it before the search can spin. The final token
run refused all 40 with no timeout. All signed token extremes and two
values sharing a low word survived the round trip on every backend.

[Repeated benchmark](oracle/bench-repeat.csv) used the wider library.
Checksums still match on nine pairs. One Rust run took 11.53 ms and
its noise control took 8.94 ms. K ranged from 0.80 to 9.90 ms. These
shared-host measurements show substantial variation. Neither the
microbenchmark nor the mixed integration measures whole-crate heap
usage, copying, throughput or tail latency. The window table is fixed,
but the input and lifecycle loans may increase per-snapshot bytes.

Local helpers include sorted signed token lookup, key triples, pad
mask accounting, two-bank move links and the carry-bit distance
comparison. There is no workspace dependency to vendor. The base
files are unchanged. Rust still supplies ArcSwap, mutexes, channels,
the host callback objects, Java and NDK interaction and OS operations.
A second host is needed before certifying clock reads, registration
or diagnostic cleanup against the native platform.

The Unix integration fixture for a full stderr pipe runs on macOS,
including the child that deliberately blocks on an inline write.
It exercises the holder deadline on this host. The separate internal
Linux tests for the actual writer, descriptor replacement and SIGPIPE
remain excluded.

## Integration limits

The stock run is also the negative control for the K-call requirement.
The mixed run must match its test names and supply the expected binding
traces. A test file only gets replay credit when every case exercised
the K paths. Cases that deliberately implement a broken alternative in
the test itself can be meaningful Rust checks without entering K.

During an intermediate run the dependent holder deadline test timed
out and the seeded early-release test reported “holder returned before
owner release”. Both passed in isolation with their original deadlines.
The subsequent combined run through the window changes passed both
packages. The trace sink now opens once per process, and markers run
after a successful K call. This reduces I/O on sensitive paths without
changing timing assertions. No causal claim about the two failures
follows from the retry.

See [the gate record](evidence.json) for compiler and Rust versions,
Lean counts, runtime calls and exact commands. The macOS supplemental
fixture does not change the stock package counts. The Android NDK,
Linux pipe pinning and signal handling remain outside the host result.

## Pin refresh

The updated compiler resolves calls before pruning and accepts the
signed i64 token table. The joined program rejects duplicate declarations.
The byte comparisons use literal needles. Arithmetic uses typed words
for f32 inputs. The largest arrays also run under Node WebAssembly.
NaN hypot results compare by class. The adopted base files match
snapshot 006 byte for byte.

[Clock rerun](oracle/bench-pinned.csv) records nine more paired samples
on compiler 2f0700f0. One million translations took 0.384–0.389 ms in
Rust and 0.800–0.823 ms through K. The two carriers are 16 bytes each.
The paired checksums agreed. This excludes scheduling, JVM work,
snapshot copying and locking from the timing.

## Clean checkout audit

The check reads the compiler pin from the environment and asks rustc
for its version. It compares the vendored number, fields, roots and
license files byte for byte against the latest published snapshot.
Capture, sample regeneration, Cargo overlays and evidence all use
scratch directories. The K-only run uses committed definitions and
vectors. The Rust comparison extracts fixtures and reference bodies
after that same library has built.

The refreshed sample found a missed strict comparison when both
distances exceed the fixed-point range. The additional Rust fixture
compares (0, −40000000) with (40000000, 0) from the origin in both
orders. The distances tie and neither candidate is farther. The
refreshed input sample refused that change. Projection vectors also
cover negative zero, zero divided by zero and infinity divided by
infinity.

The eight post header words count toward the u32 slice bound. K
checks the returned tail against the remaining addressable length
before addition, after handling closure. The adapter checks the
refusal before resizing or moving a pin. The post probes exercise the
last representable size and the first refusal without allocating
multi-gigabyte fixtures. The pad directory now uses separate loans
of at most 514 words for each 256-device range. Oversized input, full capacity and closure
are tested together. A repeated take and an excessive return also
run against the stock queue in both assertion modes.

The stock runs bypass every K body. The mixed gate checks successful
binding returns, including each named top-level crossing test and
the child wait for each saturated-pipe parent. A separate executable
runs the stock and mixed public union method. Replacing the adapter
with Rust maxima produced the correct values and failed the completed
call requirement. The earlier trace-deletion count has been removed.
Build-time JNI declarations and the hash are constant data. Live
registration, handler and publication calls have separate traces.

Before independent review, the macOS check from an archive of 137c9c526
left the SHA-256 hashes of all 82 crate files unchanged. It passed
242 shell cases, 80 dependent cases and 30 additional thermal cases.
The 110 required calls in the main suites include ash_retain and
ash_register from the dependent. Both stock runs lacked the required
calls. The independent Linux audit subsequently reached the shell suite
but lacked ALSA metadata for the dependent.

The nine clock samples in that archive had matching checksums.
A million translations took 0.382–0.393 ms in Rust and 0.808–0.829 ms
through K, with two 16-byte carriers and no allocation in the loop.

## Independent review fixes

The [response](AUDIT-RESPONSE.md) covers F1 through F7. A release
return of 129 posts exposed a wake hidden by a debug-only status.
Checking occupancy alone missed that observable effect. The corrected
test records both notification counts and a subsequent admission result.
The haptic test now overwrites the transfer buffer before reading the
ring. It varies sharpness even across batches. Arithmetic NaN results
compare by class, while an opaque payload keeps every bit.

The earlier sorted pair table moved the entire suffix on a descending
insert. The new path uses three sparse directory levels. The low byte
limits the number of pairs per leaf. The host allocates and reclaims
pages and preserves snapshots. A mutation of the zero-device guard
and a mutation treating every button as an axis survived the first
sample. A zero path and a low-word mask assertion catch them now.
An exact lower rounding boundary also needed a direct quantizer input.

The Linux link helper follows the runtime discovery approach of
Exact3 game save-check. Its isolated pkg-config test on macOS used a
simulated runtime. The actual Linux build remains to be verified.
The previous assumption that integration meant complete ownership was
too broad. Seven files retain Rust state or decisions and now report
partial status with the remaining operations named.

## Verification on compiler 9d7587d8

The archive of d0fb37cfc kept all 86 crate file hashes unchanged.
All 54 replay groups passed on each target, including a run without
the Rust tree in the environment. The full gate checked 5,000,000
generated cases, refused 126 directed faults and repeated all 757
sampled edits. Of those edits, 746 failed and 11 were equivalent.
The first archived run could not write a quoted K byte string to TSV.
The driver now preserves quotes literally and checks the saved rows
against memory before continuing.

Stock and mixed runs matched on 242 shell and 80 dependent tests.
The mixed suites reached 111 required bindings on macOS. The separate
public probe required ash_union along with three other calls. The
supplemental thermal run passed 30 cases with the NDK test doubles.
The [nine clock samples](oracle/bench-audit.csv) agreed on the checksum.
Median time per million translations was 0.395 ms in Rust and 0.826 ms
through K. Both carriers were 16 bytes.

## Second review on compiler 91ed8193

The signed launch offset spans −(2⁶⁴−1) through 2⁶⁴−1. Offsets −1 and
2⁶⁴−1 share a low word. Their sign bits distinguish both equality and
the value displayed by Debug. The [response](AUDIT-RESPONSE.md) gives
the failing inputs, the new public comparisons and the result propagation
check for union. The original sanitizer startup hang did not recur.

A clean archive of 1dccb8465 passed with 440 Lean approvals,
469 residual sites and 461 emitted checks. All 54 groups passed on
each of four targets. Stock and mixed suites matched on 242 shell and
80 dependent tests. The separate thermal fixture passed 30 cases.
The [nine paired samples](oracle/bench-debug.csv) agreed on all checksums.
Median time per million wall translations was 0.396 ms in Rust and
0.834 ms through K. The measurement excludes formatting.

## Third review on compiler 335a4d45

The original check accepted a clock that called K and then recomputed
the offset or wall timestamp in Rust. It also accepted swapped messages
for multiplication and addition overflow. I reproduced all three before
changing the gate. A separate invocation now changes six completed binding
results. It checks the affected clock fields, returned values, registration
codes, union fields and panic payloads. All three seeded adapters failed
integration afterward. Two further substitutions of Rust values for the
timestamp word and registration result also failed. These controls
establish propagation for the tested outputs. The other traces record
execution. See the [round 3 response](AUDIT-RESPONSE.md).

The first clean rerun covered those fixes alone. The next change used
private function parameters for selecting active and retired window
pins. The mutation runner had to retain a named function passed as an
argument even when the caller never invoked that function directly.
K now stores pending moves as two banks of six-word rows. The lower
bank has the newest sample and the upper bank keeps an excursion.
A 64-bit occupancy mask distinguishes every slot, including slot 63.
Reading slot 64 must refuse before shifting. A mutation allowing it
survived with an empty bank. Setting bit zero before that read exposed
the invalid access on the next run. The four new equivalent mutations
compare equal lengths when selecting one of two identical byte or
haptic limits.

K also records held samples, removal times, applied lifecycle rows and
thermal readings. Contact and move storage use 1,560 and 3,080 bytes
respectively, excluding links and host pins. The queue stores raw float
bits. The host still supplies shared record identity across snapshots.
For text, the 65,536-byte admission bound does not constrain a malformed
return. The stock comparison includes a returned string with a four-byte
scalar crossing the first loan boundary. UTF-8 is checked on the whole
drained payload. The mixed path allocates a separate byte buffer on
admission, so it can transiently hold both copies of a string.

The JNI and worker changes carry both portable probes and host limits.
The Rust harvester extracts the original guards for registration, post
and event handles and haptic limits. It also reads the four exact Java
refusal messages. The live JVM exercises field reads and weak Activity
status delivery. The additional thermal fixture uses real threads and
mock NDK operations. Android method registration, NDK pointer lifetime,
Linux file descriptors and the SIGPIPE mask still need native runs.
The module facade contains only cfg attributes, declarations and
reexports. The gate compares it before the extra Darwin fixture expands
the thermal cfg in scratch.

A clean archive of 0732ba2a9 passed the K-only, default and benchmark
commands on Darwin arm64. The [gate record](evidence.json) reports
470 Lean approvals, 518 residual sites and 510 emitted checks. Each of
the four targets passed 59 replay groups. Five million generated
comparisons matched. All 153 directed faults were refused, and the
837 sampled edits yielded 822 refusals and 15 equivalences. The shell
and dependent suites matched Rust on 242 and 80 tests respectively,
reaching 126 required bindings. The thermal run passed 30 additional
tests. All 96 archived file hashes were unchanged.

The [nine clock runs](oracle/bench-u6.csv) have identical checksums.
Median time per million translations was 0.392 ms in Rust and 0.818 ms
through K. The Rust and K carriers each occupy 16 bytes. Neither loop
allocates. This measures the cost of wall translation alone.

## Update 7 on compiler 3214567e49

The pre-change archive at 03cc742837 ran K-only replay, the full
comparison and the clock benchmark. For that baseline the scratch driver
read the 335a4d45 mutation ledger as instructed. It retained the pin and
did not rerun the old sample. Before and after hashes matched for all 97
archived crate files.

### Shared records and host ownership

The binding generator now supplies seven layouts from [schema.lsrk](schema.lsrk).
Each consumer imports the records it names. The driver joins those
imports once for the library and computes the subset used in a replay.
The compiler reported no mutation sites in the declaration-only schema.

* AshFrame keeps focus, deferred loss, the first delayed save and
  overflow together. AshInbox keeps closure, loss flags and the latest
  thermal revision and payload. The lifecycle tests can still seed those
  fields. The applied-edge tests compare pointer identity across clones,
  so the host keeps immutable pins.
* AshAnchor stores projected coordinates after the original f32 divide.
  AshEvent contains the accepted variant and exact payload bits.
  The host retains shared rows and sealed movement runs. AshTransfer
  advances the UTF-8 cursor. K rebases wrapped slots and stamps when
  an invalid oversized return grows the backing array.
* AshSurface retains the last accepted size and inset observation.
  K visits the staged and live slots in order. AshRelease pairs each
  owner slot with its receipt position. The host still moves the actual
  window and runs its destructor. The publication helper keeps its
  captured closure, ArcSwap operations and arbitrary result type.
* K now gates haptic transfers, orders Activity close and listener
  delivery, accumulates motion replies and renders descriptor paths.
  The physical Android interfaces and Linux descriptor operations
  remain outside the verified host configuration.

### Differential and bypass checks

The stream probe drives the original input module and the same mixed
body used by Cargo. A million operations include 46,747 claims. Each
step compares the admission result, queue length and drained records
in order. A separate million calls compare the public distance predicate.
The motion probe now compares float words in each submitted variant.
The generators include negative zero, both infinities, NaN and a
subnormal for each coordinate, density and axis value.

The JNI probe supplies deterministic host completions to the original
source files and the actual mixed adapters. It compares one million
extent changes, one million inset reports and one million status
deliveries. Calls, error exits, exception classes, exact text and the
forwarded density bits are observable. The crate's original live JVM
tests also run. This evidence raises view_reports.rs and status.rs
to complete at their existing rung. JNI still performs the operations
and owns its handles.

Returning the stock answer for just one report exposed a gap in the
first bypass probe. Another caller of the shared formatter could fail
first. Each altered result now has to fail in the intended entry.
The probes perturb four input results and five JNI caller and binding
pairs. The control returning the stock answer produced no mismatch in
each isolated case, which the gate rejects.

The first archive failed while injecting the window-focus edit. Moving
the schema import had removed the exact fragment that the driver tried
to replace. The driver now requires a unique match and a changed replay
before it runs a negative test. An isolated replay also accepted a copied
anchor coordinate. Two asymmetric vectors now detect either axis swap.
All 183 directed edits failed in the subsequent run. The directed and
sampled fault sets overlap.

### Clean archive on 3214567e49

The [gate record](evidence.json) covers 4790ae79d1 on Darwin arm64.
All 118 archived files had the same hash after the run. Lean approved
536 sites with 536 residual sites and 528 emitted checks. Each of the
four targets passed 73 groups. The 242 shell tests and 80 dependent
tests matched by name with 133 required bindings. All 30 thermal
doubles passed. Both post contract configurations passed. The ten
million generated comparisons include one distance decision per queue
iteration and three JNI calls per generated seed.

The new sweep refused 397 of 399 edits across 14 modules. One survivor
adds an unused local array cell. The other formats a widened nonnegative
descriptor as signed. The verified old ledger contributes 822 refusals
and 15 equivalent edits across 21 unchanged modules on 335a4d45.
The compiler pin for each module appears in the gate record.

All [nine clock samples](oracle/bench-u7.csv) agreed on the checksum.
Median time per million calls was 0.438 ms for Rust and 0.905 ms through
K. Both carriers occupy 16 bytes and neither loop allocates.
