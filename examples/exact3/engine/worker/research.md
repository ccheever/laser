# Bounded worker study

## Scope and ownership

The worker has one Rust implementation file. K owns its scheduler, queue
links, free list, slot allocation, active motion, credit policy, observation
identity, clock validation, execution requests, publication and shutdown.
The host owns the engine, platform, OS primitives, typed objects and the
physical backing of the loans described in the [interface](README.md).
No dependency stand-ins are needed. Only the relevant unchanged files of
the engine API and its base vendor subtree are joined, in [order](order).
The API definitions include private records, sums and floating fields.

Directly placing a generic engine in shared state would require it to
cross a thread boundary. The reference Probe deliberately contains an Rc.
Instead a worker thread owns the engine throughout. A host slot holds
an opaque Rust payload while K owns the link and the decision to consume
or release that slot. No native pointer is saved in the K table. The
mailbox lock protects short transfers and the documented admission clock
sample. K freezes the take watermark before an engine callback can reenter
the queue. Terminal publication precedes destruction even when a queued
capability's destructor blocks.

The table grows on demand and retains its high-water allocation. At 88
bytes per live or recycled slot plus a 256-byte header, it costs more than
the reference's sequence metadata. The original single-slice layout ran out of
offsets after 390,451,569 rows. Each transition now requests at most two
rows by full-width ID. The same exchange runs against a packed test
fixture in K and a growing vector of rows in the native host. Tests
allocate, unlink and recycle ID 4,294,967,296 with synthetic high-water
state. Startup accepts even u64::MAX capacity. The tests do not physically
allocate billions of rows or exercise allocator exhaustion. A native trap invalidates
the unpublished loan. Its cost and recoverability are unknown.

## Evidence

The [capacity example](oracle/capacity.rs) links the unmodified library,
borrows the original test Probe and checks sixteen sizes including zero,
the sizes in the tests and both sides of the 32-bit address space. Rust
refuses zero with a specific diagnostic. The K test checks the whole UTF-8
message and the too-small output loan.

[The observer](oracle/harvest.py) inserts logging at the original mutex
boundaries in a separate scratch copy. Each record contains command
arguments, status, operation-specific answers, the post-state counters
and flags, and any test seed. Schedules include refusal and retry,
interrupted and unrun sequences, cancellation, unread errors, repair,
sibling takes and time samples. The original test files are unchanged.
The schedule generator and direct-presenter negative control do not
themselves call Worker. The generated schedules also drive the ordering
test. The integration runs these controls along with the other tests.

The [saved corpus](oracle/traces.json.z) is zlib-compressed JSON. Read
it with `pack.load()` in oracle/pack.py. It holds 72 schedules and
142,844 transitions. Each check records fresh schedules too. Their lengths
can vary with thread scheduling. The native ABI consumes complete traces.
The short three-build replay includes the first 180 transitions per worker.
The long replay covers every longer trace end to end, restarting with
observed Rust state and live queued inputs every 700 steps to bound Pilot
fuel. Counts overlap. Wasm runs the same tests in Node. These comparisons
cover scheduling inputs and outcomes. Opaque objects, channel timing,
thread affinity and exact scenes are checked by the original integrated
tests. The observer perturbs scheduling and is absent from integration.

Additional seeded inputs vary session, generation, node identity, phase,
revision and pressure at five capacities. Clock inputs include signed zeros,
the smallest subnormal, infinities, NaN and the largest finite reading.
One probe interrupts a running call with more queued work. Another has
no window receiver. Private tests exercise individual request transfers,
waiting, self-join, row requests, effect order, refusal and the
fault hooks. The AppKit configuration is a Rust cfg build of this crate.
It exercises the scheduling branch without starting a native UI.

Three more probes run against stock and adapter in the AppKit build.
They check the exact text scale, paired transfer of nonempty work and
cancellations, sequence overflow and both disconnected synchronous calls.
The overflow test seeds the last available number under the lock. Only
the field receiving that seed differs between implementations. Checked
addition produces the same panic text in the pinned test profile. A K
test separately covers the release wrap at zero. Other boundary tests
order stopped, full, invalid-clock and sequence refusals, and ensure
a failed replacement preserves the old observation.

The first integration pass links the library emitted by Laser. A second
pass adds [entry counters](oracle/calls.py) to the emitted definitions
and compares the same suites. The harness checks the worker and dependent
separately. The combined worker mask must contain all 31 operations and
five dispatch stages, plus effect, empty, diagnostic and capacity paths.
The negative control supplies correct answers from Rust and requires
the corresponding K entries to disappear. Five wrong answers must
each fail a running test. See the [audit response](AUDIT-RESPONSE.md)
for the limits of both checks.

The worker has no text parser, codec, serde derive or platform math.
The [scalar check](oracle/scalars.rs) compares clock admission and
complemented ingress against Rust on 1,050,020 readings. It treats
NaNs as one refusal class and preserves accepted bits, including both
signs of zero. It also checks both mappings of every Unicode scalar in
the refreshed vendor tree.

## Misses and corrections

- An initial offline build reported `can't checkout from
  'https://github.com/expo/ibex3': you are in the offline mode`. A single
  locked Cargo fetch populated the scratch cache. All builds use offline
  locked resolution. Overlapping builds of two workspaces sharing a
  target also caused `error[E0463]: can't find crate for exact_apple_session`
  in rustdoc. The reproducible run uses one scratch overlay sequentially.
- An early seed replay failed at unbounded step 18, field 1. The Rust
  test seed disables the credit predicate only. Synchronous waits still
  see the physical capacity. The test driver preserves that distinction.
- The first larger shutdown sample failed at step 104, field 12. Rust
  detaches queued completions without reopening credit at termination.
  K now debits reserved ends only during normal execution.
- Restoring the stock library with a preserved old timestamp let Cargo
  reuse the observer. Its trace directory was gone and the run reported
  `called Result::unwrap() on an Err value: NotPresent`. Writing the
  restored file with a fresh timestamp fixed the stale executable.
- Early fault runs reported `2 SURVIVED` in admission and `23 SURVIVED`
  in publication. They exposed missed private guard combinations, dispatch
  results, settlement and AppKit coverage. A second pass missed a changed
  deferred wake condition. A terminal mutation then reported a synchronous
  zero as an unrun sequence. The suite now enumerates the wake truth table
  and checks release without a sequence for a queued channel. The mutation
  sample is bounded, and the [evidence](evidence.json) distinguishes these
  tests from five runtime binding bypasses.
- A second seed reported `1 SURVIVED` at state.lsrk line 195. The
  changed program wrote a batch count into the motion fields of a
  recycled post slot. The wide-slot test now checks every motion word
  after that transition. The current budget covers that condition.
- The independent audit shortened the running-motion copy by one word.
  The saved schedules missed a lower queued revision. A direct test and
  a newly recorded AppKit case now each fail that change. A sweep beyond
  three seeds found missing startup, wrap and row-loan checks. See
  [the audit findings and exact regressions](AUDIT-RESPONSE.md).
- The stale vendor copy failed both directions of a Unicode 18 pair on
  every build. Snapshot 006 and the toolchain's full scalar comparison
  correct this even though the worker never calls the case converter.
- A stock observer run exceeded the 5 ms ceiling for four reads with
  6.439875 ms. Buffering trace rows avoids file writes during the probe.
  Logging and contention can still affect wall-clock measurements.
- The header-only ABI test passed three-arm replay but failed the
  Wasm Lean cutpoint check at its bounded loop. Twelve explicit calls
  test the same operations with certification enabled.

## Timing and memory

The workload and timing rule were specified in the first interface commit.
Twelve pairs alternate fresh optimized Rust and K-backed processes.
[Raw samples](oracle/bench.json) include the sequence checksum and peak
resident bytes. The host timer covers 65,536 press admissions behind a
blocked constructor and the next refusal. Both arms also verify terminal
order. Peak RSS includes startup, Rust payload slots and teardown.

| Arm | Median ms | Range ms | Median peak MiB |
|---|---:|---:|---:|
| Rust | 1.992 | 0.932–2.140 | 10.27 |
| K with host | 5.873 | 5.511–10.364 | 23.06 |

The median paired K/Rust time ratio was 3.00, ranging from 2.72 to
5.91. The six Rust-first pairs had a median ratio of 3.06 and the six
K-first pairs 2.91. A descriptive percentile interval for the median
was 2.82 to 3.11 (20,000 paired bootstrap resamples, Python random
seed 432, sorted indices 500 and 19,499). This measures sampling
variation within the run. It cannot capture other machine loads or
separate allocation, metadata and call overhead. The K-backed process
was slower and used more memory in every pair. Keep shipping Rust.

## Final run

The [recorded run](evidence.json) matched 142,812 fresh transitions and
142,844 committed transitions. All 111 short and 206 long tests passed
optimized native, ASan/UBSan, Pilot and Wasm. The suites overlap by
1,440 transitions. Lean accepted 346 of 725 library sites and retained
379 checks. These results assume valid entry conditions and do not
prove thread scheduling or resource lifetime.

The stock and K-backed runs each passed 41 default worker tests, 42 in
the AppKit configuration and 34 Apple Inputs tests. The dependent kept
two upstream ignores. Three boundary probes passed on both workers.
Four further probes passed on the stock observer and the adapter.
The instrumented build reached all 42 expected worker entries and
23 in the dependent. The correct-answer bypass lost nine entries.
Five wrong answers each made a running Rust test fail.

All [413 mutation trials](oracle/mutations.tsv) were refused without
timeouts. This includes 17 capacity, 175 state and 221 mailbox trials.
Six changed an exclusive range to invalid syntax. The separate 16
review faults and three new condition controls all failed named tests.
The [audit response](AUDIT-RESPONSE.md) documents the additional named
controls and the difference between compiler and test refusals.

The complete check ran from a Git archive of 50ccd00d8 on macOS arm64
with a fresh Laser cache and an existing offline Cargo build cache.
Content hashes, file modes and modification times were identical for
all 41,630 entries before and after the run. A separate copy without Rust sources passed both K suites and both
Wasm runs with RUST_TREE unset. The independent Linux x86-64 run
preceded these changes. Deployment remains untested.
