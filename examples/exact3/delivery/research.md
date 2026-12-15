# Delivery pilot study

Timing rule fixed before measuring. Use nine alternating pairs plus a repeated
Rust control for 20,000 passes over the same telemetry keys. Check successful
counts before accepting a pair. Record elapsed nanoseconds and process peak
RSS. Include the Rust allocation for ASCII folding and K binding overhead.
This small filter cannot establish delivery performance or adoption parity.

## Telemetry key slice

[observed] The filter matched all three calls extracted from tests/faults.rs
and 30 boundary and seeded inputs across the three arms and Wasm. The two
mutations change uppercase folding and substring exclusion. The initial filter in isolation had 11 approved
sites and three residuals. K searches borrowed str bytes without allocation.
[Raw timings](oracle/bench.txt) give medians of 3.102 ms K and 6.873 ms Rust
for 140,000 calls. Peak RSS was 2,228 KiB for the combined process. This
includes both libraries and excludes compilation. The original creates a
lowercase string per key. That algorithm difference limits interpretation.
The initial harness failed with E0514 from invoking rustc in the Laser
directory and E0463 from assuming target/release/deps. Running in the Rust
tree with Cargo's artifact list fixed both.

## Admission

[observed] The runner harvests both directional calls and safe-mode checks
by redirecting call sites in a scratch copy of the test to a recording
wrapper. A separate integrated run leaves the tests byte-identical.
Forty-four vectors include invalid ranges, stage precedence, optional
surfaces, a 128-bit mask, bad mask syntax and optional digest mismatches.
They check refusal codes, surface names, reader/writer versions, missing
bits and remediation bytes. The ABI uses a typed Rust encoder and K byte
offsets. K scans the candidate collection list for each reader collection.
This can be quadratic. Public Rust record construction, serde and formatting
of refusal details remain outside this check. Hostile raw packets are outside
the internal typed ABI. Never give these offsets to a network decoder.
[observed] Workspace tests initially passed except for the Apple doctest
(E0463, missing exact_delivery dependency). RUSTDOCFLAGS now supplies the
generated bindings. The 126 passes include three fixtureless returns.
The K range entry points cannot preserve Rust const evaluation. The trial
uses runtime calls for those two queries. The updated compiler dc92ac9b
supports shared scalar records. No shared nominal record was duplicated
here, so that feature does not replace the packet ABI.

## Blob streaming

[observed] Read requests, lengths and end statuses from an instrumented
Read against unmodified verify_blob matched on 18 traces. Nine further
vectors cover the digest codec. The standard library adds one native test
to those 27. An early harness expected exactly 27 and failed the count
assertion. The corrected harness also checks the independent Wasm count.
K keeps 64 pending bytes, eight chaining words and five u64 control words.
The shim lends a 16 KiB buffer and forwards read and write completions.
A complete transfer needs a one-byte probe. The Read oracle sees the
sink's result but cannot inject a partial write into that private sink.
The integrated adapter runs the same code against real files.

## Publication and restart

[observed] The test example signs a release with the original fixture, stages
metadata and one blob, activates, starts a boot, marks first pixel, demotes
and prunes. strace records both the foreground child and its independent
restart. It injects EIO or kills the foreground child on entry to one
selected operation, starting at creation of the store. The harness compares ordered requests,
return codes, read and write contents, the entire resulting file tree, then
the next process's launch, quarantine, retry and resulting files. It also
supersedes a transfer inside the reader callback. Descriptor numbers,
temporary names, process-specific pointers, timestamps and inode numbers
are normalized. A crash here models process death. It cannot model power
loss or loss of device caches. Injection includes close and initialization.
The matrix excludes multiple simultaneous faults, injection on the retry,
non-file syscalls, other cancellation timings and other application journeys.
Results are in [journey.jsonl](oracle/journey.jsonl).

[observed] The first crash probe reported "= ?" instead of "INJECTED".
The harness checks the interrupted syscall and child exit signal. Another
failure exposed random tempfile paths inside an I/O error. The first
getdents64 cleanup failure left two transfers. Their observed directory
orders differed across processes. The harness requires both builds to
reproduce every observed full order before accepting that schedule.
Five additional record vectors compare real boot and checkpoint frames.

## Stage and activate

[observed] The two K continuations drive the order of 40 staging and 26
activation operations. Some requests still invoke Rust helpers. The adapter
retains a root error through prefix publication. The stage epoch is computed
only after revalidation. Eight projected Rust answers check floor consumption,
retry epoch and installed stage. A first integrated comparison passed the
Rust tests but failed the trace. The parent of blobs was closed before
fsync. Keeping that handle until the clock request restored the order.

## Boot

[observed] Thirty-two results from signed fixtures cover the window boundary,
a timestamp preceding first pixel, pre-pixel inference, explicit crashes,
OS termination, backgrounding and clean exit. The activation and last boot
ID projections also match after a second restart. The marker uses a fixed
nine-byte stamp and the durable first-pixel clock. A K command requests the
marker read only when the stage needs it. The adapter still owns projection
of BootRecord and transfer of generation and owner leases.

## Collection

[observed] The K sweep counts every name toward a 32-entry transaction and
checks the checkpoint under each fresh lease. Release retirement and
temporary handling distinguish a missing pin, a busy pin and a vanished
directory. A K directory frame requests list, child open, descent, unlink
or empty directory removal. Rust holds the live descriptor stack, visits the roots
and lends storage for the K root index and retained set. The 11 Rust-derived counts
cover batch boundaries and malformed digest names. Those counts alone do
not establish which blobs were removed. Workspace tests and ordered
journey comparisons cover actual contents on their inputs.

## Local trust dependency

[observed] The checkout lacks chain and release policy functions despite
the planned interface. trust.lsrk supplies round-robin signature selection,
pair deduplication, clock and span comparisons, epoch union, immutable pins,
root and release sequencing. vendor/trust is copied unchanged, as is
vendor/crypto/sha512.lsrk from data/crypto. The build lowers the K front end
then prepends Laser std SHA-256 and UTF-8 in the same order used by trust.
A unique symbol prefix avoids duplicating SHA exports across libraries.
The scratch trust adapter replaces parsing, Ed25519 and verification
bodies. The Rust trait remains callable for observed signature hooks.
Rust retains the transport records, field projection, identity comparison
and error construction. The verifier expects canonical key IDs from the
bounded protocol. It has no independent cryptographic review.

[observed] The direct vectors cover one genuine and one changed signature,
root clock boundaries, and pinned sequences. The threshold check separately
visits duplicate and distinct key entries. Passing a small sample does not
prove equivalence of signature implementations on arbitrary curve points.

## Session and asset boundaries

[observed] Thirteen projected host results exercise size and trusted-clock
gates, launch status and active JSON. A private test exercises the failed
resume path. K requests rearming and decides when to abandon. Rust holds
the optional tokens and executes the requests. Twenty-three further
vectors use signed asset paths and reads from real installed generations.
Transfer reservation has a bounded collision retry and a lease. Snapshots
probe after an exact read. Staging rechecks both checkpoint handles even
if the content was already present. The shim projects file handles in
drop order and retains allocation of the snapshot and generation backing.

## Faults

[observed] All six original symbolication calls were intercepted, with
additional missing-site, repeated-frame and digest vectors. K owns lookup,
archive mismatch order, decimal keys, summaries and FIFO eviction. The
adapter materializes a selected archive column, including copies of every
location. This can cost more memory and time than the original BTreeMap
lookups. It also holds typed queue payloads and allocates storage as K
increases its high water mark. The K checks compare ordinals and summaries.
Rust tests compare release IDs and exercise the separate telemetry projection.

## Envelope and migration

[observed] The adapter projects strings already ordered by the typed caller.
K compares both target names, checks ABI, plan, grants, capabilities, schema
and optional contract in order. A sorted K permutation of digest offsets
replaces the second BTreeMap. It can require quadratic moves. K selects the
first intact recovery that can read both versions. Both floor writes are
sequenced by the acceptance controller. The adapter retains the Rust error
renderers, decoded manifest, projected identity comparisons, lease slots and
the I/O for each verification request. The 21 projected cases include a
duplicate digest with inconsistent length.

## Records and file requests

[observed] The boot writer assembles the JSON from 30 fields and six
digests. The maximum-width test supplied a 1,014-byte example. Its private
serde definitions and fixture are collected into the standalone harness.
The unchanged workspace test exercises serde and K hex conversions.
The full K writer is tested by the captured input separately.
The K reader controller selects length checks, snapshot rechecks, header
checks, identity work and ownership refusal. Rust still decodes the JSON.
A common write request controller covers file preparation, publish and
unconditional temporary cleanup. Open generation checks the selected
release twice across the lock handoff. The host bundle controller checks
declared and supplied digests before taking the missing path.

[observed] Moving the index operation from after the third to after the
fourth file survived a count-only check. The initial result was
`{"ok":true,"passed":9,"failed":0,"arms":["native-o3","native-asan-ubsan","pilot"],"elapsed_ms":367.667}`.
The private check now requires the correct cursor at the index request.
The same mutation was caught. Other earlier build errors included E0107
from importing the delivery Result alias into the fault recorder and
`K line 215: index a named slice` in the frame comparison. Explicit
std::result::Result and passing a count alongside the fixed array fixed them.

## Startup and replay audit

[observed] The startup continuation orders owner and binary hashing,
directory setup, lease acquisition, embedded initialization, clock-only
changes and advancing stored trust. A separate continuation releases the
lock to inspect active and recovery receipts, reacquires it and checks for
staleness. K rejects reserved bundle components and checks the bootstrap
size before calling the Rust JSON decoder. A changed schema-floor test
survived when both the read and write constraints failed at once.
`{"ok":true,"passed":27,"failed":0,"arms":["native-o3","native-asan-ubsan","pilot"],"elapsed_ms":522.701}`
Adding an independently readable lower write and valid higher write exposed
the change. Six startup mutations are now detected.

[observed] Paired Cargo runs compare passed case names. A typed forwarding
layer records the set of completed K calls on each named test thread in
the mixed run only. [cases.tsv](oracle/cases.tsv) omits anonymous workers
and includes named subprocesses. For example, a work_subprocess hit
comes from a subprocess with an input, as well as a parent test inventory
entry which can return early. First reporting missed a multiline
should_panic attribute. The extractor now checks the number of declarations
in each file. Hits demonstrate execution of those functions. A hit alone
cannot show that K owns the entire behavior under test. Mixed-only test
rows conservatively stay at rung 1. K symbols used in tests are recorded
separately from the uninstrumented syscall histories.

## Rollback and cleanup

[observed] Six resume results and ten explicit rollback outcomes exercise
wrong store, stale epoch, unreadable schema, wrong boot stage and a clock
at the stability deadline. The report controller orders quarantine and boot
writes before dropping the owner. The suspended generation remains reachable
if background publication fails. The directory recorder includes the
unaltered private Rust module in the harness, tests real files, creation
collisions and non-UTF-8 names, and compares leaf classifications. A K
packed set handles retained digests. Its linear scans can cost quadratic
time. Rust still walks the observed directory lists and owns handle slots.

[observed] Snapshot 001 of base supplies text comparison in the fault
identity check. The tracked copy is unchanged. The joined scratch file
expands tabs to two spaces after the compiler reported
`K line 167: mixed indentation. Use one tab or two spaces per level throughout the file`.
The native-only vector helper in 001 is unsuitable for stored handles
and the Wasm replay. No numbered JSON or hashing snapshot was available.

[observed] The expanded trace runner includes initialization, close and
the system calls of a second process. The first run stopped at close 5
with exit 101 in Rust std on the reference side.
`unexpected error during closedir: Os { code: 5, kind: InputOutputError, message: "Input/output error" }`
This exact panic, corresponding writes, unwind and subsequent retry are
now compared. No other unexpected nonzero exit is accepted. An injected
EIO replaces a call, so a failed close need not have released its handle.

## Metadata handoff

[observed] The on-device command loops cover launch, manifest inspection,
trust and stage checkpoint admission, quarantine, staged blob streaming
and reuse from the binary. Digest lookup in the embedded receipt stops at
the first matching item. Rust still provides the trait iterator. The JSON
reply writer uses digest and length arrays. Its vectors compare bytes and
ordering against the original bridge, using the original missing list as
the input to the writer. Independent missing-set checks are narrower.

## Ownership and the host boundary

[observed] The progress unit is a single explicit K request. K remembers
the epoch, cursor, selection, partial writes and whether a rename was
published. It chooses the next command after a completion, including
failure and cancellation. The driver owns a collection of slots and
projects the requested operation on those slots. A request to verify an
existing release can itself drive another series of K requests.
A crash drops the transient slots. A fresh delivery instance reads the
published files. Any rollback after publication has to start from those
files, including the case of a successful rename followed by failed sync.

[observed] Physical lines from `python3 -B oracle/size.py` at this checkpoint

| Component | Lines | What the count includes |
| --- | ---: | --- |
| Local K | 2,052 | All non-vendored product files |
| Borrowed K | 1,180 | Trust, SHA-512 and base 001 including unused copies |
| Driver Rust | 2,351 | Includes both delivery and trust fragments |
| Driver Python | 570 | Installer plus inline Rust replacements |
| Integration and timing helpers | 168 | 19 Rust, 149 Python under adapter |
| Remaining oracle and runner | 1,829 | 900 Rust, 562 K, 350 Python, 11 JavaScript and 6 shell |
| Matching original delivery lines | 2,436 | Of 4,404 physical source lines |
| Matching original trust lines | 717 | Of 1,516 physical source lines |

The two matching-line estimates use exact ordered blocks from Python
SequenceMatcher in corresponding files. They include imports, declarations,
comments, braces and platform-specific code. They exclude the test files,
generated bindings and newly inserted helper files. They are indicators
of remaining Rust, not counts of executed decisions. The supplied inventory
adds one line per file compared with splitlines. Coverage retains the
supplied counts. Neither adapter code nor inherited Rust earns port credit.

[observed] The driver is still too thick. Rust constructs and decodes typed
serde records, converts errors, keeps and drops file descriptors, allocates
slots, resolves embedded receipt traits, obtains wall clocks and provides
the shared mutex. It still compares several projected identities and
selects some diagnostic text, marker and manifest paths. Rust chooses
temporary names and runs the underlying file and platform primitives.
Even though the K protocol chooses publication order, drop order still
depends on local declaration order. Rust also builds the signature and
archive input columns. A fully independent library would need its own
typed storage, codecs and host resource protocol.

[inferred] The single most useful compiler change would be **generated
continuations for typed host requests with move-only handle slots**.
One declaration would capture the pending request, borrowed buffers and
handles, and define the allowed replies and cleanup. Today the stage
driver, the nested file driver and each suspended operation all repeat
the slot declarations, integer dispatch, error storage and take/drop
logic. A generated continuation could leave the Rust side with one
dispatcher for read, write, rename, sync, remove, list and lock primitives.
It would also make it possible to check stale replies and lifetime order
at the point of use. This would not supply missing serde implementations.

## Limits on the evidence

[observed] Tests run on Linux. Only portable functions were built for Wasm.
The compiler's approved and residual site counts apply to joined module
builds and include repeated shared code. A residual check stays in the
binary. Lean does not prove equivalence, byte-for-byte persistence,
cryptographic soundness or crash safety. The Rust fixture inputs, including
standalone recordings of private definitions, are stronger than hand-coded
predicates. They do not fully cover the crate. Many recorded answers are
projections. Branches exercised through host calls run only in the native
mixed integration. Counters or hashes can miss different intermediate
states. The wide fault matrix covers one particular signed release trace.
The probe compares full normalized sequences in memory. The committed rows
save the operation, outcome, lengths, restart result and hashes of the
matched histories. A mismatch leaves the two expanded histories in scratch.

[observed] The root BLOCKERS.md records minimal compiler diagnostics.
Public const methods cannot call generated runtime functions. K cannot
directly express the open host callbacks, borrowed record fields, nested
digest arrays and variant payloads used here. Returning a native arena
produced an unsafe scalar result and the Wasm build failed on LaserArena.
One test scanning 64 MiB exhausted Pilot fuel. The direct bounds cases
therefore separate size checks and smaller payload tests. Some remaining
work is implementation effort rather than a demonstrated language limit,
including the JSON codecs, other helper decisions and wider replay.

## Paired timing and memory

[observed] [Raw second run](oracle/paired.txt). The repeat of the key
workload reported 10.806 ms Rust, 5.425 ms K, 11.109 ms Rust control
and 2,300 KiB process high water. It still admitted 40,000 of 140,000
keys. This differs appreciably from the first measurement on this
shared machine.

The second workload starts a fresh process and temporary store, creates
the same signing fixture, stages a manifest and one six-byte blob,
activates the update, launches, records first pixel, explicitly rolls
back and prunes. Both release builds use the release profile with symbols
retained to verify linkage. Each has one warmup, then nine pairs in
alternating order. GNU time reports the child peak RSS. The parent
measures launch through exit in nanoseconds, including process startup
and the time wrapper. Compilation and the subsequent restart probe are
excluded. The K run here includes all remaining Rust work.

| Measurement | Rust | Mixed K and Rust |
| --- | ---: | ---: |
| Median elapsed | 28.017 ms | 35.096 ms |
| Range | 17.671–55.410 ms | 22.838–54.336 ms |
| Median peak RSS | 2,304 KiB | 2,304 KiB |
| Successful runs after warmup | 9 | 9 |

The median within-pair increase was 7.372 ms. All RSS readings matched
at the reporting resolution. This cannot resolve small differences in
live storage. Other lanes and the trace comparison were active. The
sample includes signing, disk sync latency and scheduler variation.
It gives no reliable estimate for a larger release or a pure K crate.

[observed] A follow-up native owner experiment accepted both read-only
and edited byte slices. Its three pushes and 16,386-byte readback worked.
The Rust type for an owner session failed both Send and Sync bounds
with E0277 on NonNull. The original Asset, Generation, FaultSinkQueue
and TelemetryRing pass the same checks. The generated owner also lacks
the Wasm target. I retained borrowed slots instead of making a new
unchecked thread-safety assertion. The complete owner and diagnostics
are in the lane's BLOCKERS.md. A compiler-supported transferable owner
would address this separate storage issue.

## Checked result

[observed] The full check at compiler dc92ac9b and Rust fa6a2bcc passed
17 module builds. Across those builds 1,528 sites were approved and
702 remained checked at runtime. There were 354 Rust-derived vectors,
13 additional private checks and three tests from linked Beam sources.
All 370 tests passed on native O3, native ASan/UBSan and Pilot. All
367 exported delivery tests passed on Wasm. All 98 seeded K changes
were rejected by a failing test. The internal K controls above are
separate from the ignored upstream Rust mutation driver.

[observed] Stock and mixed Cargo runs each reported 126 passing tests and
one ignored. Of 124 declared delivery cases, K calls were observed in
120. Three clean-machine tests returned before fetching their missing
fixtures. The ignored seeds driver compiles patched Rust. All three
Apple dependent tests passed. The fixture helper has no cases. Three
test rows have focused rung 3 evidence, one has a rung 2 replay and
seven have mixed native replay with only a conservative rung 1 claim.
All ten source rows are partial at rung 2. Three test files stay
untouched. No source file has been independently reviewed.

[observed] The instrumented signed journey had 701 traced calls, followed
by 98 calls on a normal restart. The callback supersession returned
StaleRelease after 491 traced operations and made 60 more on restart.
The complete comparison passed 1,404 schedules, comprising those two
paths plus 701 single EIO injections and 701 process deaths. One EIO
schedule reproduced the closedir panic. Eight schedules required matching
more than one directory order. Temporary names, descriptor numbers and
process-dependent metadata are normalized. The permanent files are
compared by path and content hash. Observations do not include file
mode, durability after device loss or file identity after restart.
