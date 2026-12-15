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
it with `pack.load()` in oracle/pack.py. It holds 68 schedules and
142,908 transitions. Each check records fresh schedules too. Their lengths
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

The adapter records each completed operation once per test process.
Worker and dependent processes use separate directories. The check
requires all 31 worker operations and five dispatch stages, and requires
the dependent to initialize and run the worker. Each of five binding
bypasses must make a named Rust test fail. Compilation failure alone
cannot pass a negative control. The worker has no text parser, codec,
serde derive or platform math. It refuses invalid clock readings,
including every NaN class, and preserves accepted binary64 bits,
including both signs of zero.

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
  after that transition. Both samples run during the full check. They
  may include the same change, so trial totals count executions.

## Timing and memory

The workload and timing rule were specified in the first interface commit.
Twelve pairs alternate fresh optimized Rust and K-backed processes.
[Raw samples](oracle/bench.json) include the sequence checksum and peak
resident bytes. The host timer covers 65,536 press admissions behind a
blocked constructor and the next refusal. Both arms also verify terminal
order. Peak RSS includes startup, Rust payload slots and teardown.

| Arm | Median ms | Range ms | Median peak MiB |
|---|---:|---:|---:|
| Rust | 1.094 | 0.978–3.800 | 10.27 |
| K with host | 3.140 | 2.753–12.781 | 24.90 |

The median paired time ratio was 2.84, with all pairs between 1.34 and
5.60. These shared-machine samples overlap a clean Cargo build. They
do not isolate the cost of allocation, linking, dispatch or the ABI.
Per-call crossings and the extra metadata are plausible costs. There is no performance parity claim.
Keep shipping Rust. A future pass could measure separate observation
storage for the rare motion case.

## Final run

The [recorded run](evidence.json) matched 142,896 fresh transitions and
142,908 committed transitions. All 311 three-build tests also passed
on Wasm. Lean accepted 327 of 693 library sites and retained 366 checks.
These checks assume valid entry conditions and do not prove thread
scheduling or resource lifetime.

The stock and K-backed runs each passed 41 default worker tests, 42 in
the AppKit configuration and 34 Apple Inputs tests. The dependent kept
two upstream ignores. Three boundary probes passed on both workers.
Four further probes passed on the stock observer and the adapter. We
observed all 31 worker operations and all five dispatch stages, with
19 distinct operations or stages in the dependent.

All [177 mutation trials](oracle/mutations.tsv) were refused, with no
timeouts. This includes the second seed that previously let a delivery
count reach motion storage. Seeding that change alone now reports
`FAIL test_ew_wide_slots` on all three builds. Five separate adapter
bypasses each made a running Rust test fail.

The complete check ran from a Git archive of 200ab3555 on macOS arm64.
Hashes and file modes matched before and after for all 30,256 entries.
An earlier archive of 7cf5b86d3 passed with fresh Cargo and Laser output
directories. A separate copy without Rust sources passed both K suites
and both Wasm runs with RUST_TREE unset. Linux x86-64, independent
review and deployment remain untested here.
