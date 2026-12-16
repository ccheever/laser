# Android session findings

## Scope

The portable join and native arenas are experimental. K replaces all of
the extent calculation in ranges.rs. Most source files mix K with a Rust
host. A rung on a partial file applies to the behavior in its ledger note.
The remaining lines in that file do not earn port credit. See the
[ledger](coverage.csv) and [run record](evidence.json).

The experiment starts at the Exact3 pin, builds the original crate for
the oracle, then installs adapters in scratch. Original tests are compared
byte for byte before the integrated run. The host integration exercises
all features and the real SDUI server. It leaves the device exports out.
Named test threads log their first return from each instrumented binding.
A trace proves the call occurred. It cannot prove that every assertion
depends on its result. The chart test must return from the vector decoder,
draw lowerer, target parser and partition step. A call with a discarded answer can still leave a trace.
The Cargo build guard checks the installed function and macro bodies
against a committed manifest. Every changed body has a separate negative
build. A source rejection occurs before type checking. Some original
bodies also refer to fields removed by the port. The guard alone cannot
establish semantic dependence on the value returned by K.

## Observations and representation

* The header loan is 48 bytes on this arm64 host. The extent table has 23
  entries. A Rust visitor populates every side table independently, and
  the harness measures both empty and nonempty arrays. Native addresses
  remain pinned by the live Revision. The host reads pointers, K computes
  byte extents, and the borrow expires on settlement. Other native layouts
  would need the same schema check.
* Wrong tickets in either half, wrong generation, stale revision and a
  matching refusal are evaluated on one live loan. The oracle subtracts
  the per-boot generation origin and cancels the random ticket key after
  observing Rust. This preserves mismatches without recording entropy.
  Concurrent worker startup produced live generations 2 and 3 on repeated
  runs. Failed posting must retain the recovery latch. After refusal a
  press stays blocked through the replacement whole until acknowledgement.
* A control record has a sizing pass and a filling pass. Both are K.
  The Rust facade lends UTF-8 fields and unrun sequences while holding
  typed notifications. Unavailable buffers must keep the pending drain.
  The lock and JNI object lifetime do not cross the portable ABI.
* K decodes targets in source order, ignores malformed rows, orders signed
  zero using raw bits and breaks ties by point index. Equal keys retain
  input order. A label stays a span until the host projects the Rust value.
  A packed x slice serves standalone queries. Integrated queries use one
  probe per partition step because the caller can mutate the public Vec.
  Paint, gradient, shape and path cursor probes cover the output tape.
* The byte arena refuses a second initialization. The owner harness
  exercises two independent slots, destruction, restart and short copies.
  A scratch variant with a 1,024-byte quota refuses 1,025 bytes, rolls
  back, and accepts a full-size retry. Only the native owner executes
  these lifetime tests. Its portable IR verification does not certify
  host locks, allocation or generated native optimizations.

## Differential and integration

The pinned corpus contains 200 Rust observations. They cover 60 scrub
queries, 47 extents, 19 input results, nine each for measurement and
viewport, eight target tables, seven touch slops, six each for signed
arguments, borrow decisions and digests, five settlements, four each for
release JSON, notifications and haptic codes, and three each for handle
kinds and vector records. The three laser test arms and the Wasm runner
also execute 18 private-state and boundary probes. The Wasm executable
uses a 1 MiB stack for the oversized wire fixture. The native JVM bridge
and the entire Rust crate were never run in Wasm.

The native generator compares one million examples each for target rows
and labels, vector wire admission and error selection, digest bytes and
input actions. The vector generator mutates one chart and truncates some
records. A matching admission does not compare all decoded geometry.
The input generator treats a full queue as a well-formed Back action and
compares press payloads separately. Repetitions are included in the counts.
There is no claim of exhaustive grammar, concurrency or device coverage.

The float harness compares one million finite inputs or pairs per function
against Rust libm and the platform implementation. K uses the shared
integral and roots modules. All libm bits matched. The Mac platform ceil
had no differences. Platform hypot differed in 12,848 pairs by at most
one unit in the last place. A separate native generator covers every viewport, measurement,
time and slop argument with both signed zeros, infinities, a subnormal,
NaN and random bits. It compiles the original measurement and viewport
expressions in isolation and checks the scalar timing and slop rules.
It compares the result bits and admission status. This Mac selected
negative zero on both mixed-sign min ties and positive zero on max ties.
The adapter probes those choices on the machine doing the build.
Only arm64 macOS was available. The other target remains unmeasured.

The Android host suite passed 43 tests and ignored one JVM case. The
SDUI suite passed all 40. All 43 Android test threads and nine SDUI test
threads logged a K return, including one SDUI Android chart path. The
unmodified suites exercise real workers, opaque carriers, files,
signed-update fixtures and K calls together. The worker, Motion, delivery host and codec adapters reuse upstream
projections. Android limits
their installation to the scratch copy. The VM invocation case is ignored
by the original suite. A host build of the Hello example has no Android
exports. The VM test expects 44 bytes at line 175, which differs from the
48-byte native extent. That discrepancy is unresolved.

## Shared code and remaining work

The build byte-compares vendor files with their providers. The Android
join uses Base snapshot 007, vector record types and decoder, delivery
transfer and trust helpers, delivery wire and host decisions, and engine
worker with its API dependencies. Two local SHA-256 name adapters forward
to the shared compression and initialization functions. There is no local
hash implementation. The Motion join uses its own immutable dependencies
and sibling declarations. Format-7 uses the Plan lane's source selector,
schema constants and typed projection. The joins remain separate so their
frozen types and schema helpers do not collide.

Remaining host work includes the decoded Plan and roots as Rust objects,
core engine product creation, Snapshot.apply and item access, the live
revision and notification payloads, typed command delivery, store and
trust operations, Ibex evaluation, and JNI pointers, exceptions and
resource cleanup. Gesture and chart objects are still allocated as Rust
collections. Those paths require either the rest of a dependency or
a host resource that the K boundary cannot retain today. The VM and
catalogue paths also need platform execution. Ordinary bindings accept u32 lengths. Native owner
methods reject slices longer than i32::MAX. The packet projection passes
fields in pieces and K records whether each piece continues. Java buffers
already have a signed limit. Input, digest and vector calls need only the
first byte past their accepted bound to reject an oversized record.
Very large targets, control fields and per-owner arena exhaustion remain
unverified. A mutex protects the plan owner. Packets have one owner
across the channel. Both Send assertions depend on their numeric,
reference-free storage.

## State and verification added on compiler 3214567e

* Native K owns the issued shell sequence and pending drain bytes. The
  registry harness compares release order with a Vec and checks byte
  equality after failed publication. It probes lengths around both
  32-bit limits without allocating a giant VM buffer.
* Motion queue comparisons use a Rust Vec model of stable retain and
  take. The K rows retain six IEEE words, four UTF-8 spans, node, tag and
  the optional before-key flag. The adapter reuses Motion's CommitRow
  conversion. It still exposes the original borrowed event slice.
* The delivery owner stores explicit field spans and command bytes.
  Native tests compare the bytes before and after handoff and check
  rollback with independently bounded data and span arenas.
* The JNI operation oracle extracts the unmodified commit loop from
  jni.rs. Both loops run with fallible mock Java calls. They compare
  every created string, array index, error and local deletion in order.
  The generated extent oracle calls the original RevisionView over live,
  variably sized native arrays and compares both address and length.

## Failure log and authoring friction

* The first overlapping Cargo run ended with `error[E0463]: can't find
  crate for exact_core_engine`, the same for exact_vector, and
  `error: doctest failed`. The serial stock rerun passed including
  rustdoc. The scratch harvest example initially imported the installed
  range implementation and failed to resolve crate::ffi. It now leaves
  the overlay before the integrated test build.
* `ValueError: Rust vectors changed` came from recording absolute generation
  numbers. The relative comparison above made repeated harvests stable.
  `error[E0463]: can't find crate for laser_motion which exact_motion
  depends on` came from passing the generated rlib only to Motion. The
  workspace wrapper now supplies dependency lookup paths to all consumers.
* A first sample left two faults each in control sizing, the unknown
  array guard and the draw cursor. Additional tests cover a zero-capacity
  output, out-of-range identifiers, a short gradient tape and a cubic
  followed by another record. Another sample accepted an exact-fit
  diagnostic guard changed from >= to >. The replacement probe checks
  both exact size and one byte short. A redundant inactive status bit
  was equivalent, as recorded in [the survivor log](mutation-survivors.tsv).
  The writer now uses one status flag. The final sampling rule is six
  seed-1 faults per local implementation file, including the native owner.
  A mutant that prevents arena cleanup from terminating is refused by the
  harness deadline. A second check rejects 41 [named faults](oracle/faults.tsv).
  Each module must pass an unchanged control, then the altered module must
  compile and fail a test without fuel exhaustion. These checks cover queue
  compaction, stale loans, recovery, dropped replies, diagnostic lengths,
  integer ceilings, stable ties and other high-risk decisions. Samples do
  not establish exhaustive mutation coverage.
* A wide literal inside as_i64 was inferred as u32 and rejected with
  LSR0105. Typed u64 bindings fixed the tickets and signed minimum.
  LSR0002 rejected a variable named out. I used buf. Mixed indentation
  across published sources required tab expansion for the main join.
  The lane's BLOCKERS.md includes minimal host-language reproducers.

## Timing and memory

[Raw samples](oracle/bench.txt) compare 100,000 chart queries over 4,096
ordered targets, alternating call order for nine pairs. Every checksum
was 204730416. Median time was 1,539,083 ns for Rust and 3,826,959 ns
for K. Packed coordinates occupy 16,384 bytes versus 163,840 for the
full Rust rows including empty labels. These representations serve the
same query but store different information. Peak RSS was 2,128 KiB for
the combined process. There is no per-language RSS attribution. The
benchmark excludes decoding and the integrated per-probe boundary.


* The first delivery sample accepted a disabled rollback at
  native/packet.lsrk line 20. A quota test now checks the stored byte
  count when the span arena fills. The first quota probe assumed 1,024
  rows fit a 1,024-byte budget. It failed at s.append. The revised test
  counts successful reservations and checks both refusal paths.
* A generated measurement at case 10079 returned canonical NaN bits
  2143289344 where the stock product preserved 4294293715. Passing the
  size bits through the ABI and quieting the input explicitly fixed it.
  The first commit probe used fail as a loop name and received LSR0002.
  Renaming the variable to fault resolved the parser rejection.
* An intermediate run stopped at `AssertionError: installed entry
  inventory changed`. Its loaded generator predated the six-byte input
  window. The manifest and fresh installation now use the same adapter.
* The stock JNI test stopped the first integrated cleanup loop at
  jni/tests.rs:446 with `gestureTakeCommits must delete per-commit local
  string refs`. It inspects the actual function source for each deletion.
  The host now performs all three explicit calls under the corresponding
  K release operations. The test and the simulated reference traces
  passed without altering the Rust tests.
