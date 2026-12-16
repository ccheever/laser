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
draw lowerer, target parser and partition step. The runtime manifest requires each
listed K entry to return at least once. A discarded answer can still leave a trace.
The Cargo build guard checks the installed function and macro bodies
against a committed manifest. Every changed body has a separate negative
build. A source rejection occurs before type checking. Some original
bodies also refer to fields removed by the port. The guard alone cannot
establish semantic dependence on the value returned by K. Ten controls
now change live return values or output buffers in the traced bindings.
They cover all eight rung 3 source rows. Each requires a passing control,
an injection marker and a failing assertion in the same test executable.

## Archive procedure

The archive test runs `git archive HEAD | tar -x -C "$root"` with a new
scratch directory. It inventories the extracted entries by relative path,
mode, modification time and SHA-256 of each file or symlink target. The
standalone run unsets both Rust source variables. The full run uses a
separate build directory, copies the reference tree into scratch, and
requires a byte-identical Rust harvest. A second inventory checks for
checkout writes after both commands. The Cargo and Laser caches may
already contain dependencies. All 84,655 entries in the archive of
`9b5693ccd6` matched after both runs. The portable join had 867 approved
and 662 residual Lean sites on each target. No Linux host or Android
runtime was available. See [the audit response](AUDIT-RESPONSE.md) for
the supplemental Darwin x86-64 execution and Linux ELF link.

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
  K chooses the next record part. The host supplies chunks with at
  most one MiB of encoded output each. The header always counts the
  entire field. Seven direct comparisons run the adapter beside Drain,
  including UTF-8 split across chunks, a refusal with a repair string,
  pending sequences and a ticket with both words set. Synthetic lengths
  above 2^32 exercise the header separately. The lock and JNI object
  lifetime do not cross the portable ABI.
* K decodes targets in source order, ignores malformed rows, orders signed
  zero using raw bits and breaks ties by point index. Equal keys retain
  input order. A label stays a span until the host projects the Rust value.
  AndroidTarget is a shared record. K counts candidate rows and owns
  the merge arena. The older adapter allocated two six-word buffers
  proportional to every input byte. The new one lends a single output
  array sized by candidate lines. Arena exhaustion and short output
  are tested separately.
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

The pinned corpus contains 202 Rust observations. They cover 61 scrub
queries, 47 extents, 19 input results, nine each for measurement and
viewport, nine target tables, seven touch slops, six each for signed
arguments, borrow decisions and digests, five settlements, four each for
release JSON, notifications and haptic codes, and three each for handle
kinds and vector records. The three laser test arms and the Wasm runner
also execute 21 private-state and boundary probes. The Wasm executable
uses a 1 MiB stack for the oversized wire fixture. The native JVM bridge
and the entire Rust crate were never run in Wasm.

The native generator compares one million examples each for target rows
and labels, vector wire decoding, digest bytes and input actions. A quarter
of the target cases pair adjacent negative floats in reverse point order.
An additional million public target lists compare both the packed and
borrowed scrub paths with stock. All 799,007 partitioned and 200,993
unpartitioned cases agreed. The wire
generator changes one byte of the chart and sometimes truncates it. Both
the validator and the full adapter projection run beside the original
decoder. The 491,262 accepted cases compare records, re-encoded bytes,
draw operations, group opacity and stroke width bits, hit targets and
scrub results. The other 508,738 compare the exact first error.
Another 1,115 cases cover all 22 errors and successful results. They vary
every alignment, node, paint and verb tag and include invalid UTF-8,
nested groups, parents, transforms, dash budgets, segment counts, row
references and labels spanning the 64 KiB wire boundary. Some cases
have multiple errors to check which one Rust reports first.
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
The harness compares NaNs by class, other float results by bits and
admission by status. This Mac selected
negative zero on both mixed-sign min ties and positive zero on max ties.
The adapter and edge harness use the same non-inlined measurement and
observation expressions with independent inputs in each order. Both
debug and optimized Darwin x86-64 runs selected the second operand on
both ties. These supplementary runs used Rosetta and rustc 1.99.1, the
installed toolchain with that target. The arm64 oracle uses the pin.

The Android host suite passed 43 tests and ignored one JVM case. The
SDUI suite passed all 40. All 43 Android test threads and nine SDUI test
threads logged a K return, including one SDUI Android chart path. The
unmodified suites exercise real workers, opaque carriers, files,
signed-update fixtures and K calls together. The worker, Motion, delivery host and codec
adapters reuse upstream projections in the scratch copy. The VM invocation case is ignored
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
catalogue paths also need platform execution. Ordinary bindings accept
u32 lengths. Native owner methods reject slices longer than i32::MAX. The packet projection passes
fields in pieces and K records whether each piece continues. Java buffers
already have a signed limit. Input, digest and vector calls need only the
first byte past their accepted bound to reject an oversized record.
The chart parser accepts a single u32 slice. A larger input receives
a binding refusal, and there is no parity claim for that case. Search
over the public Vec uses 64-bit indices. Probes exercise the partition
at 2^32 and midpoint arithmetic near u64::MAX. Physical multi-gigabyte
allocations and per-owner exhaustion remain unverified.
A mutex protects the plan owner. Packets have one owner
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
  was equivalent. The writer now uses one status flag.
  Twelve unchanged modules retain 96 seed-1 samples. New 40-fault sweeps
  for boot, targets and scrub initially left 12 survivors. Added tests
  cover infinity and NaN classification, unsigned negative zero, absent
  gradients, path labels and closure, and the last scrub comparison.
  The final sweeps refused 116 of 120 faults. The four
  [equivalent changes](mutation-survivors.tsv) assign identical values
  or remove unreachable bounds checks. Across all 15 implementations
  212 of 216 samples were refused. A mutant that prevents arena cleanup
  from terminating is refused by the harness deadline. A separate check
  rejects 42 [named faults](oracle/faults.tsv), including audit M12.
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

* A wake precondition changed from `closed.len>0` to `closed.len>=0`
  survived. K now returns false on an empty buffer before either read
  or write. A one-word event also refuses without changing its first
  word. The new checks passed and all twelve session samples failed.
* The typed merge initially gave `LSR0105 expected SlabView[AndroidTarget],
  found Slice[AndroidTarget]` for a read-only argument. An exclusive
  slice loan works. A shortened row slice also gave `LSR0107 unknown
  method as_mut_slice`. The test now lends one complete slot for two
  rows. The named rounding fault initially stopped at
  `AssertionError: ('boot', 'size*h')` after a new variable named half
  created a second match. It now identifies the full product expression.

## Timing and memory

[Raw samples](oracle/bench.txt) compare 100,000 chart queries over 4,096
ordered targets, alternating call order for nine pairs. Every checksum
was 204730416. Median time was 2,403,583 ns for Rust and 7,404,625 ns
for K. Packed coordinates occupy 16,384 bytes versus 163,840 for the
full Rust rows including empty labels. These representations serve the
same query but store different information. Peak RSS was 2,112 KiB for
the combined process. There is no per-language RSS attribution. The
benchmark excludes decoding and the integrated per-probe boundary.
The shared machine was busy. Rust samples ranged from 1.51 to 16.52 ms
and K samples from 3.88 to 18.80 ms. These timings are descriptive.
