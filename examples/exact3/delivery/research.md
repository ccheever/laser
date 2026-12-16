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
[Historical timings](oracle/bench.txt) from the first compiler give medians of 3.102 ms K and 6.873 ms Rust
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
Sixty-five vectors include invalid ranges, stage precedence, optional
surfaces, a 128-bit mask, bad mask syntax and optional digest mismatches.
They check refusal codes and messages, surface names, reader/writer versions, missing
bits and remediation bytes. The ABI uses a typed Rust encoder and K byte
offsets. K walks the two ordered collection lists once per direction.
The table-digest and grant comparisons use the same ordered merge.
K now emits the complete Format-7 refusal text, including decimal values,
the offending key and digest, and Debug quoting for both invalid masks.
It borrows a bounded destination, retains its byte position across calls
and advances by complete scalars when escaping. Fixed replay uses 64-byte
loans. The Rust adapter appends 256-byte loans into the returned String.
Rust still constructs public records and enum values and handles serde.
The internal packets assume well-formed typed inputs.

[observed] [The Rust generator](oracle/debug_ranges.rs) finds transitions
between Unicode-escaped and other characters in string Debug output.
There was no corresponding Debug table in base 007. The full command
regenerates [this constant](tables/debug_ranges.lsrk) with Rust 1.100.1
and compares it byte for byte. K uses base_scalar and binary search,
with separate branches for quotes, backslashes and short escapes.
The native comparison embeds every scalar in an invalid mask and checks
the whole Result from the public Rust function. The portable cases cover
the exact ten-byte space needed by a six-digit escape and a following
closing quote on the next loan.

[observed] Workspace tests initially passed except for the Apple doctest
(E0463, missing exact_delivery dependency). RUSTDOCFLAGS now supplies the
generated bindings. The 126 passes include three fixtureless returns.
The K range entry points cannot preserve Rust const evaluation. The trial
uses runtime calls for those two queries. The pinned compiler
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

[observed] The sweep counts every name toward a 32-entry transaction and
checks the checkpoint under each fresh lease. K orders the active, healthy
and staged roots by digest, detects length conflicts, compares canonical
checkpoints, indexes the retained set and controls traversal. The caller
lends opaque names and backing bytes. K distinguishes absent, leased and
vanished releases. The first integration passed the Cargo tests but the
ordered journey failed. The blob directory closed after transfer cleanup.
Moving the handle into the sweep request releases it before cleanup.
The regression appeared as two misplaced fcntl and close events.

[observed] The directory driver replaces the whole original module.
The runner also includes the stock private directory source in the
independent Rust recorder. Creation, collision, rename, missing entry,
unlink, sync, non-UTF-8 names and nonregular files are covered on Linux.
Fallback ancestor checks run in the portable protocol tests only.
The first collection mutation pass missed the empty temporary directory
and empty union. Both are now checked, including the equality boundary.

## Trust dependency

[observed] The merged checkout at e8e8008207 supplies the K verifier.
vendor/trust contains unchanged library, parsing, serialization, epoch,
threshold, release and dispatch code. The verifier consumes the exact
signature transcript, including the key, signature and message, from
the Rust fixture. The runtime adapter calls the original verifier trait
so application hooks still run. The default verifier uses K Ed25519.
K controls policy and signature ordering. The adapter in oracle/adapter/trust.rs
is based on the trust lane's public projection and links to the safe
delivery binding library. The old policy probes now live only under
oracle. Binary upgrade still needs a distinct rule in startup.lsrk.
It takes the union even across disjoint epochs and marks it unknown after
32 distinct identifiers.

[observed] The build prepends Laser std SHA-256 and UTF-8 after lowering.
A separate symbol prefix prevents collisions. The streaming SHA-256 helpers required by trust and
SHA-512 come from data/crypto. The direct cases include a genuine and a mutated signature,
clock boundaries, release pins and an ordered threshold probe. They give
no independent review of the curve implementation.

## Session and asset boundaries

[observed] K requests marker access, handles contention and poisoned locks
and chooses whether to retry a positional write. The host retains guards
and dispatches OS operations. Each asset generation contains a tagged
provider slot or an indexed name table with immutable blob rows. K
looks up installed names, requests open and snapshot, decides capacity
and checks metadata, contents, EOF and digest. A u64 cursor selects up
to 16 MiB per ABI loan. K also writes the transfer name from the PID,
seconds, nanoseconds and retry counter. Signed paths, real installed reads,
missing assets, exact-zero backward seeks, C1 controls and decimal
name boundaries are part of the 73 asset vectors. They include 24
BTreeMap comparisons for prefix-related and missing keys. K validates
names in loans of at most 16 MiB. The retained state distinguishes an
empty component, one dot, two dots, ordinary text and a pending C2 byte.
The portable test tries every split of each path. The native generator
tests a million splits. An adapter probe puts a boundary inside U+00A0
and U+009F and before a trailing double dot.

## Faults

[observed] All six original symbolication calls were intercepted, with
additional missing-site, repeated-frame and digest vectors. K owns lookup,
archive mismatch order, decimal keys, summaries and FIFO eviction.
A K helper borrows and fills an Arena[DelSite]. Each frame now searches
its sorted numeric keys or Ibex byte ranges by binary search. The arena
lives for one request. The adapter materializes a selected archive column, including copies of every
location. This can cost more memory and time than the original BTreeMap
lookups. It also holds typed queue payloads and allocates storage as K
increases its high water mark. The K checks compare ordinals and summaries.
Rust tests compare release IDs and exercise the separate telemetry projection.

## Envelope and migration

[observed] The adapter projects strings already ordered by the typed caller.
K compares both target names, checks ABI, plan, grants, capabilities, schema
and optional contract in order. K sorts digest offsets with 32 stable byte
passes and compacts equal rows. A conflict in the valid prefix takes
precedence over the first invalid path. K selects the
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
the change. The current check has eight startup mutations.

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
packed set handles retained digests. K sorts each retained batch in place with a heap,
compacts duplicates and uses binary search for each name in the sweep. Rust owns the live handle slots and applies K's index to the list.

[observed] Snapshot 007 of base supplies text comparison in the fault
identity check. The tracked copy is unchanged. The joined scratch file
expands tabs to two spaces after the compiler reported
`K line 167: mixed indentation. Use one tab or two spaces per level throughout the file`.
The earlier native-only vector helper was unsuitable for stored handles
and Wasm replay. The shared JSON events do not supply the typed serde
interface or its errors. The transfer protocol needs incremental SHA-256
compression.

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
| Local K | 3,090 | Handwritten product files |
| Generated K data | 1 | Unicode Debug range constant |
| Borrowed K | 1,790 | Trust, SHA-256, SHA-512 and base 007 text |
| Driver Rust | 3,817 | Includes both delivery and trust fragments |
| Driver Python | 714 | Installer plus inline Rust replacements |
| Integration and timing helpers | 1,819 | 1,227 Rust, 592 Python under adapter |
| Remaining oracle and runner | 4,532 | 1,409 Rust, 2,501 K, 602 Python, 11 JavaScript and 9 shell |
| Matching original delivery lines | 2,017 | Of 4,404 physical source lines |
| Matching original trust lines | 197 | Of 269 lines in the replaced trust lib.rs. Sibling modules are unlinked |

The two matching-line estimates use exact ordered blocks from Python
SequenceMatcher in corresponding files. They include imports, declarations,
comments, braces and platform-specific code. They exclude the test files,
generated bindings and newly inserted helper files. They are indicators
of remaining Rust. The supplied inventory adds one line per file compared
with wc -l. Coverage uses the latter, 10,783 lines over 24 files. Adapter
code and inherited Rust receive no port credit.

[observed] The driver is still too thick. Rust constructs and decodes typed
serde records, converts errors, keeps and drops file descriptors, allocates
slots, resolves embedded receipt traits, obtains wall clocks and provides
the shared mutex. It still compares several projected identities and
selects some diagnostic text, marker and manifest paths. The host supplies wall time, process identity and platform primitives.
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
digest arrays and the full Rust variants used here. The early native arena experiment
returned an unsafe scalar. On 3214567e the result has only a C interface.
The Wasm build still requires owners to stay inside the call.
A scan of 64 MiB exhausted the earlier default Pilot fuel. On 3214567e
it passed all three arms with 200 million fuel. The direct bounds cases
separate size checks and smaller payload tests. Some remaining
work is implementation effort rather than a demonstrated language limit,
including the JSON codecs, other helper decisions and wider replay.

## Additional audit checks

[observed] The review preceding 03cc742837 found two unresolved streaming SHA-256
functions in the transfer and trust joins. The compiler accepted both
and finalization wrote zeros. I reproduced this with a single undefined
initializer on 335a4d45 and 3214567e. The [small example](../feedback/repro/delivery-undefined-call.md)
still returns `Ok(1) [0]`. Both delivery joins now include the unchanged
crypto source. Their tests compare all 32 bytes with exact-trust for
eight message and split combinations, including abc. The runner checks
the actual materialized source, including test helpers and lowered Beam,
for duplicate names and bare calls with no definition or known builtin.
This scan covers the syntax used in these joins. It is not a general
compiler fix.

[observed] The seeded native comparison uses public stock calls for
hex encoding, hex decoding, origin validation, telemetry attributes and
Format-7 admission. The last compares complete Result values, including
the refusal string. The generator extracts the private asset path
predicate and the expression decoding a 17-byte marker from the pinned
source into the Rust oracle. The directory filter compares opaque bytes
with the two navigation names. Receipt length compares eight bytes with
u64::from_le_bytes. Those two controls use Rust primitives. The digest
name reference comes directly from collection.rs. Seeking compares
success and position with std::io::Cursor, including failed moves. The
identity check uses two ordered slice comparisons. The index checks
compare installed prefix keys with BTreeMap and multi-batch digest unions
and deletion decisions with BTreeSet. A second path comparison splits
the bytes at varying offsets, including inside UTF-8. Each
operation has one million trials, including repeats. Inputs with invalid
UTF-8 are possible for directory names and binary fields. The public str
functions take valid UTF-8. This does not test the typed JSON decoders
or independently exercise the entire trust dependency on random inputs.

[observed] The original Linux pin test failed in the stock run with
`a generation must hold exactly one pin`, `left: 0`, `right: 1`.
The shared cache moved behind a symlink. The fixture prefix used its
logical name while /proc/self/fd returned physical paths. Resolving
TMPDIR before both runs fixed this without changing the assertion.
An obsolete run reached `StopIteration` looking for TRACE_BEGIN after
the trace runner switched build directories. The corrected six-scenario
smoke test passed. The new runner checks its inputs again before injection.
The initial generated mask suffix failed with `error[E0308]: mismatched
types` and `expected char, found &str`. The generator now appends strings.
The adapter also preserves the cursor error display for invalid seeks.

[observed] Switching integration directories exposed a stale Cargo hit
on an external binding. The error was `error[E0463]: can't find crate
for exact_delivery` in the Apple doctest. The cached delivery rlib had
the earlier build timestamp. Rustc receives the K library via the workspace
wrapper, so Cargo did not see the change. The wrapper filename now hashes
the binding library, both overlaid source trees and the wrapper itself.
Cargo built a new delivery rlib under a different hash. The integration
retry reused portable checks only after validating their source, vector,
library and tool fingerprints.

[observed] The earlier six inversion tests missed a Rust decision at a
second caller of the same symbol. The new comparison
checks all 153 compiled sites in 127 consumers, including the two
del_unreferenced calls and both del_dir_flags calls. The binding records
the caller after K returns. Two fresh processes run a named test, first
with the real answer and then with a single changed result or cleared
output. A pass in the second process is a failure of the audit. A third process
replays the ordinary scalar and all edited slices in Rust, without
calling K at that site. The missing marker must reject that substitution.
In 146 cases the replay passed the underlying test and in seven it
failed. All 153 lacked the live marker. The replay uses answers
captured in the passing mixed run. It is a test
of the call audit. The stock Cargo arm is the independent Rust reference. Returning
the Rust flags after discarding K and computing the blob decision in Rust
both gave two passes in scratch. Skipping the blob call gave no marker.
All three violate the required outcomes. This shows dependence for the
tested inputs. It cannot prove the absence of alternate branches.

[observed] The external sample used 40 edits per local file.
The [per-file records](oracle/mutation-runs.tsv) retain 436 refusals and
four equivalent changes for eleven files at 91ed8193. At 3214567e I
kept 79 refusals and one equivalent change for faults and transfer.
I repeated assets, collection, directory and evolution after changing
the portable tests. All 160 edits in those four samples failed. In
total there were 675 refusals, five [equivalent changes](mutation-survivors.tsv)
and no timeouts. The previous asset equivalence at line 167 was absent
from the new sample. The 13 vendored files belong to dependency ports.

[observed] The first samples on the new code left five changes alive.
New tests cover short and long snapshots, a missing staged blob, receipt
completion after the length read and validation of a staged reader when
the direct reader suffices. For the fifth, a zero-length mask could read
the first count byte as a plus sign. The new vectors compare 42, 43 and
44 map entries. The surviving change accepts the empty mask only at 43.
The production guard rejects all three. The runner checks each retained
sample's compiler, vendor inventory, joined source, generated tests,
vector bytes and log through [mutation_inputs.py](oracle/mutation_inputs.py).

[observed] In the independent audit on 03cc742837, C2 skipped compaction
for a singleton in the second manifest. The native generator caught it.
The new portable replay compares three names in each of five two-call
BTreeSet states. In particular, 05 must still be retained after inserting
03. A separate Rust substitution for SeekFrom::End passed the earlier
checks. Each seek mode now has a reply inversion. The skipped invocation
and a discarded result both fail their own tests. The adapter generator
checks a million seeks against Cursor, including both refusal text and
position after failure. [The response](AUDIT-RESPONSE.md) gives the cases.

[observed] In the first archive at b94ff5aae the stock launch suite
reported `1 passed; 12 failed` with `called Option::unwrap() on a None
value` at launch_work.rs:454. RUST_TEST_THREADS=1 made libtest prefix
the nested work_ns= line with a test name. I changed the runner to
serialize the outer tests on the command line and use three threads for
the child harness. All 13 launch tests passed. Deleting the boot success
line from the log gave `incomplete test log` with 125 names for 126
passes. The counter excludes the nested filtered result.

[observed] The standalone and full runs use a fresh archive of ed5c086bf8.
The K build reads committed K, the checkout's standard library and
committed answers. Base text matches snapshots 005, 006 and 007. The
runner compares the bytes with the latest publication independently of
the vendor directory name. Before an earlier refresh the test for U+A7DD
and U+0277 failed with `laser_test_del_unicode18`. It passed on 006.
The current copy is from 007. Trust and crypto files match 03cc742837.
On Darwin the byte-name test uses the same Rust filter in memory and
marks the non-UTF-8 disk probe unrun. The Linux injection matrix uses
strace. The independent reviewer ran 03cc742837 on Darwin arm64. That run
passed 114 Cargo tests and ignored one. Its unrun items are recorded in
the audit response. I ran the new changes on Linux only.

[observed] Installed names exceeding a single u32 loan stay in owned
rows. K keeps u64 bounds and asks for pairs of byte windows. The adapter
forces this route with a four-byte table limit and three-byte windows in
a separate test. Retention uses pages of up to 134,217,727 digests. K
sorts and deduplicates each page and stops the scan on the first hit.
A two-digest limit tests membership through several pages, including
cross-page duplicates. I did not allocate more than 4 GiB for these tests.
Other typed packets still need checked u32 conversion in the driver.
The native probe checks the maximum representable count and its successor
without allocating a four-gigabyte array. Fallible count paths return
InvalidInput. Some typed packet builders still use checked unwrap or
expect when the public carrier has no size refusal. An oversized packet
can therefore fail at that boundary. The comparison does not establish
Rust parity for arbitrarily large typed values.

## Index growth after the audit

[observed] The full check records one wall-clock sample per size in
`rung3.index_timings_ns`. A separate [nine-run series](oracle/index-samples.csv)
repeats the same `audit::indexes()` on the same release K libraries.
The scratch main calls it nine times in one process, each call testing
all four sizes in increasing order. I kept the original optimized rustc
flags and assertions. I ran it once with std::time::Instant and repeated
the series with only the clock replaced by Linux clock_gettime using
CLOCK_THREAD_CPUTIME_ID. The following medians are thread CPU milliseconds.

| Rows | Rust map | K union | K manifest | K lookup of every key | Mixed admission |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 2,000 | 0.031 | 0.822 | 0.295 | 0.669 | 0.127 |
| 4,000 | 0.059 | 1.802 | 0.593 | 1.383 | 0.251 |
| 8,000 | 0.119 | 4.014 | 1.190 | 2.882 | 0.900 |
| 16,000 | 0.533 | 8.862 | 2.318 | 6.136 | 1.664 |

The reference collects reverse-ordered digest slices and row ordinals
into a BTreeMap. K builds a sorted, deduplicated packed array for union
and a separate stable permutation for manifests. The last two columns
use ordered table keys. Each lookup must return its original ordinal,
and admission must agree with the stock contract result. Bindings
include the test instrumentation with recording disabled. At 16,000
entries the median wall times were 0.777, 10.679, 2.311, 6.373 and
1.576 ms in the same column order. The results include scheduling noise.
The Rust map and K union have different output representations.

[inferred] The K union is still expensive. With room for the previous
set and the full batch, the adapter triggers one heap sort and one
compaction per nonempty batch. Repeated sorted insertion has been
removed. The bound for that batch is O(n log n) in the combined length.
A caller lending an undersized buffer can cause additional compactions.
A sweep uses binary search. The manifest uses 32 stable byte passes.
Ordered contract comparisons advance one or both cursors on each step.

## Paired timing and memory

[observed] Samples at ed5c086bf8 on 3214567e and Rust
1.100.1 gave median elapsed times of 12.808 ms Rust, 7.017 ms K and
12.810 ms Rust control. The combined process peaked at 45,112 KiB.
Every run admitted 40,000 of 140,000 keys. The first historical run
had quite different times on this shared machine.

The second workload starts a fresh process and temporary store, creates
the same signing fixture, stages a manifest and one six-byte blob,
activates the update, launches, records first pixel, explicitly rolls
back and prunes. Both release builds use the release profile with symbols
retained to verify linkage. Each has one warmup, then nine pairs in
alternating order. The parent collects child peak RSS using wait4
and converts Darwin bytes to KiB. It measures launch through exit in
nanoseconds, including process startup. Compilation and the subsequent restart probe are
excluded. The K run here includes all remaining Rust work.

| Measurement | Rust | Mixed K and Rust |
| --- | ---: | ---: |
| Median elapsed | 24.506 ms | 36.661 ms |
| Range | 16.289–31.678 ms | 28.783–53.804 ms |
| Median peak RSS | 45,112 KiB | 45,112 KiB |
| Successful runs after warmup | 9 | 9 |

The median within-pair increase was 15.182 ms. The wait4 high-water
mark can include memory inherited from the Python launcher before exec.
These equal readings cannot resolve the memory used by delivery itself.
A separate Linux measurement at that revision with GNU time
(`command time -f %M` on each release executable) measured 1,536 KiB
for the combined telemetry run. Rust measured 2,304 KiB three times.
The mixed arm measured 2,304 KiB twice and 3,072 KiB once. Each launch
used a new working directory and TMPDIR.
An initial manual measurement reused the reference store and returned
`Err(Quarantined)` for the next launch. The paired runner always uses a
fresh directory. Other lanes and the portable checks were active. The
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

## Checked result before moving the store rows

[observed] The full check at 3ed1867bc7 on compiler 3214567e
covered the two audit gaps. It passed 555 tests per Laser arm, 552
exported Wasm tests, 143 seeded changes and 1,404 signed schedules.
The following run at ed5c086bf8 includes the additional work in the
partial evolution.rs and lib.rs rows. Both use Exact3 fa6a2bcc.

[observed] Across the 17 new builds Lean approved 2,394 sites and
1,232 retained runtime checks. The previous totals were 2,271 and 1,163.
The evolution join gained 124 approvals and 75 runtime checks, including
the repeated base text source. The asset module lost one approval and
six residuals. I verified the old path function separately at 6/12 and
the new path functions at 5/5. Carrying the component state removed
the subtractions and backwards lookups. The rest of the module stayed
at 54/100. No approved operation became a residual check.

[observed] There were 503 Rust-derived vectors, 75 additional private
checks and three tests from linked Beam sources. All 581 tests passed
on native O3, native ASan/UBSan and Pilot. All 578 exported delivery
tests passed on Wasm. Each of the 154 seeded changes caused a test
to fail. These fixed cases include private probes. The ignored upstream
Rust mutation driver and the external sample of 680 changes are separate.

[observed] The standalone run with RUST_TREE unset built 17 native
libraries, executed 578 exported tests on Wasm and passed all 581 tests
on the three Laser arms. All 13 vendored K files matched the corresponding
sources. The 64 MiB fuel test and Wasm arena diagnostic reported in
the previous study used this compiler. Only internal arenas and borrowed
slices are used by the portable implementation.

[observed] The two Cargo suites each reported 126 passing tests and one
ignored. The filtered subprocess repeat is excluded. Replacing the mixed
result with the stock run failed the call audit. Omitting any of 122
expected entries from the observed set also failed, with all the other
entries present. The evidence records completed calls for each dependent
test and preserves the per-case delivery log. All three
exact-apple-delivery tests passed and called K. In delivery, 120 of 124 declared
tests completed a recorded K call. Three clean-machine
cases returned before using their absent fixtures. The ignored seeds
driver compiles patched Rust. The helper module has no cases. Two test
rows have focused rung 3 evidence, one has a rung 2 replay and eight have
mixed native replay with only a conservative rung 1 claim. I lowered the signed
Format-7 fixture to rung 1 because its complete input runs only through
the mixed native adapter. The reviewer confirmed the prior coverage at 03cc742837.

[observed] The delivery test threads recorded 14 of the 17 exported
asset functions, 12 of 15 collection functions, eight of ten directory
functions and all four transfer functions. Calls inside K are invisible
to that instrument. Windowed reads call del_read_asset, retention calls
del_retention_length, the set operations call del_keep and del_digest_name,
and directory traversal uses del_entry. Supplemental tests exercise
del_path_window, del_wide_lookup and the fallback del_ancestor. The delivery threads
recorded six of the eight exports in files.lsrk. The Apple dependent
and the supplemental signed bundle test reached the other two,
del_bundle and del_lookup. The host row remains partial.

## Signed comparison before moving the store rows

[observed] 1,404 compared schedules passed. The runner paired one
successful signed journey and one callback cancellation with 701
single EIO faults and 701 process deaths. Each side ran a fresh
restart and retry. The ordinary launch had 701 foreground calls and
98 restart calls. Cancellation returned StaleRelease after 491
calls and made 60 on restart. The runner matched multiple
directory orders in 10 schedules. One injected error triggered the same closedir panic
on both sides.

The comparison normalizes temporary names, descriptor numbers and
process-dependent metadata. It observes paths and content hashes,
excluding file modes and file identity after restart. See the earlier
publication section for the scope of injection. The native integration
exercised Unix. Three source rows reached rung 3 on this basis. The
directory, collection and asset implementations use caller-supplied
storage and primitive host requests. The other seven source rows remain
partial at rung 2. In particular a request to read a manifest can still
reach a Rust JSON decoder outside these three files.

## Store rows and checkpoint writers on 3214567e

[observed] After the merge at eb226e467b, the unchanged baseline passed
on Linux. Lean approved 2,394 sites with 1,232 residuals. The 503 vectors
contributed to 581 tests on each native and Pilot arm, 578 on Wasm.
All 154 fixed changes failed. Both Cargo suites passed 126 with one
ignored. There were 15 million generated comparisons plus one million
live seeks, 122 omission checks, 153 challenged sites, six reply probes
and 1,404 matched schedules. Seven needed multiple directory orders.
The program previously recorded 675 refusals in 680 mutation samples.

[observed] The new store and handoff modules import one DelBlob record.
Each uses a single borrowed array and compacts a prefix in place. The
repair filter now sees the actual length. On an unsuccessful lookup
it keeps the row for repair. Inspection distinguishes missing and
corrupt data from fatal errors. The driver no longer pushes answers
onto a second list. The Rust fixture keeps the old file descriptor open
while staging again, so inode reuse cannot hide a replacement.

The release comparison checks the sequence and digest. K emits the
quarantine filename, signed stage and stage and trust checkpoint headers.
The authenticated timestamp and targets limits bound the signed output.
Header bytes reach the existing K frame writer. The trust body, receipt,
envelope and manifest still use Rust codecs. This prevents a promotion.

[observed] Seven additional native comparisons use a million inputs each.
Three compare K bytes with the pinned private Rust serializers. Two
compare with Rust equality and formatting. Two simulate file completions
and compare the ordered kept rows against Rust filters. Those last two
are model comparisons. The stock store vectors exercise actual files.
No new entry takes floating-point arguments.

[observed] The first vector build duplicated digest_hex and imports
(E0428 and E0252). Reusing the existing prelude fixed both. A zero-length
fixed array failed LSR0102. The native generator supplies a real empty
slice. The first sampled changes left eight survivors in store and three
in handoff. New tests include stale activation, exact-fit buffers,
short digests, empty inspections, invalid completions and floor equality.
Both final samples refused 40/40 with the fast command. The other
15 samples retain their original pins. Total refused was 676/680.

[observed] Integration initially failed E0308 in audit_reply_checkpoint
because its inputs still had the former generic type. It now supplies
the same serialized number and oversized string. The first two retries
failed the live-call check for record.rs:77 in the root-prefix revocation
case. Activation and staging had bypassed selection. Restoring selection
only in activation missed that case again. Both now call selection before
comparing IDs. The targeted test passed normally, failed with the changed
reply and lost its marker with replay. The full runner resumed after
validating all completed module fingerprints and rebuilt integration.

[observed] The store revision repeated the nine alternating signed
pairs on Linux. Median elapsed time was 21.825 ms for Rust and 31.125 ms
for the mixed build. The median paired difference was 9.348 ms.
The mixed build took longer in 9 of nine pairs. The median wait4
peak was 43,008 KiB for Rust and 43,008 KiB for the mixed build.
The telemetry, K and Rust control medians were 12.365, 5.980 and
12.080 ms. Separate GNU time samples in fresh stores gave Rust
peaks of 2,304, 2,304, 2,304 KiB and mixed peaks of
2,304, 2,304, 2,304 KiB. Combined telemetry peaked at 1,536 KiB.
The noise and retained Rust prevent any claim of K parity.

[observed] The full store check at 3214567e49 built 17 modules.
Lean approved 2,465 sites and left 1,278 runtime checks.
Rust regenerated 537 vectors. Native O3, ASan/UBSan and Pilot
passed 621 tests each. Wasm passed 618. All 163 fixed mutations failed.
Both Cargo suites passed 126 and ignored 1. Of 124 delivery cases,
123 passed and 120 completed K calls. All 3 dependent tests called K.
The runner rejected the stock substitution, 127 single omissions and
6 targeted reply changes. Across 130 consumers, all 158 live sites
passed and every changed reply failed. Rust replay lost all 158 markers
(152 tests passed, 6 failed). Generated comparisons matched
22,000,000 inputs, 1,000,000 additional adapter seeks and both
Unicode checks over 1,112,064 scalars each. All 1,404 Linux schedules
matched, including 701 errors, 701 crashes, one success and one
cancellation. There were 11 cases with multiple directory orders and
1 matched closedir panic.

## Boot transaction on 3214567e

[observed] The adapter no longer installs the Rust change_boot callback.
An editable DelAttempt contains the stage, armed and crashed flags,
first pixel, streak, stability and outstanding command. K selects the
operation, marker request, durable write, first error and which successful
updates relinquish ownership after dropping the transaction. Launch
selection compares the raw activation epochs, pending ID and stage in K.
K writes the launch lock name into 32 bytes including its maximum-width
epoch. The driver still projects the typed BootRecord, performs the
requested OS calls and holds the lease. Public serde traits remain in Rust.

[observed] The boot generator extracts all five pinned methods with
their original closures. A memory transaction supplies an attempt and
tracks reads, writes and lease release. Each action compares replies and
the fields of the actual stage variant. Two other generators compare
lock names and the initial owner selection against Rust formatting
and a model of the owner predicate. Real store cases cover pre- and
post-pixel exits and retry after failed persistence. The two former
callback sites now use one call in a loop. Both previous tests passed
the normal, changed and replayed controls during development. A new
site tests the launch name with a lease held across a failed write.

[observed] The first fast sweep left 13 changes. Tests now check an
overlong marker, an absent active release, both outcomes of a new lease,
counter exhaustion, a cleared streak and individual write and quarantine
requests. The repeated sweep refused 39/40. At stamp equal to first the
unchanged stability window already accepts zero elapsed time, so changing
the earlier less-than comparison to inclusive has the same result.
The equality vector checks that boundary. The combined sample now has
675 refusals, five equivalent changes and zero timeouts. The previous
timing sample belongs to the store revision. The additional boot driver
and projection cost is included in subsequent integrated measurements.

[observed] The full boot check at 3214567e49 built 17 modules.
Lean approved 2,490 sites and left 1,284 runtime checks.
Rust regenerated 548 vectors. Native O3, ASan/UBSan and Pilot
passed 636 tests each. Wasm passed 633. All 168 fixed mutations failed.
Both Cargo suites passed 126 and ignored 1. Of 124 delivery cases,
123 passed and 120 completed K calls. All 3 dependent tests called K.
The runner rejected the stock substitution, 128 single omissions and
6 targeted reply changes. Across 131 consumers, all 158 live sites
passed and every changed reply failed. Rust replay lost all 158 markers
(152 tests passed, 6 failed). Generated comparisons matched
29,000,000 inputs, 1,000,000 additional adapter seeks and both
Unicode checks over 1,112,064 scalars each. All 1,404 Linux schedules
matched, including 701 errors, 701 crashes, one success and one
cancellation. There were 6 cases with multiple directory orders and
1 matched closedir panic.

## Host configuration in lib.rs

[observed] The startup module now chooses the minimum schema and writes
the bundle ID for DeliveryBootstrap::into_host_config. A present empty
identifier stays empty. An absent identifier produces the domain, a
single colon and the channel. The adapter lends at most 4,096 bytes at
a time and reserves one extra byte for the separator. A split can fall
inside a UTF-8 scalar. Only the completed output becomes a String.
Grants, capabilities, PathBuf values and the serde projections still
belong to Rust. The public trait boundary keeps lib.rs at rung 2.

[observed] Rust supplied 27 new vectors combining empty and non-ASCII
text, optional minima, zero and u32::MAX. Seeded comparisons evaluate
the unmodified into_host_config on the same strings and random window
splits. The initial test tried to rebind a borrowed view and failed
LSR1013. Dispatching each source directly to the same entry fixed it.
Eight edits survived the first startup sample. Tests now cover the
record.json boundary, invalid replies, both recovery choices and a
failed trust write. The repeated sweep refused 39/40. The remaining
edit assigns an equal time floor to itself. Combined, 674 of 680 changes
were refused with six equivalences and zero timeouts. Neither timing
workload isolates this configuration conversion.

[observed] The full configuration check at 3214567e49 built 17 modules.
Lean approved 2,505 sites and left 1,286 runtime checks.
Rust regenerated 575 vectors. Native O3, ASan/UBSan and Pilot
passed 665 tests each. Wasm passed 662. All 171 fixed mutations failed.
Both Cargo suites passed 126 and ignored 1. Of 124 delivery cases,
123 passed and 120 completed K calls. All 3 dependent tests called K.
The runner rejected the stock substitution, 129 single omissions and
6 targeted reply changes. Across 132 consumers, all 159 live sites
passed and every changed reply failed. Rust replay lost all 159 markers
(152 tests passed, 7 failed). Generated comparisons matched
30,000,000 inputs, 1,000,000 additional adapter seeks and both
Unicode checks over 1,112,064 scalars each. All 1,404 Linux schedules
matched, including 701 errors, 701 crashes, one success and one
cancellation. There were 10 cases with multiple directory orders and
1 matched closedir panic.

## Launch inputs in host.rs

[observed] del_launch_input handles the three HostSession JSON entry
points. K chooses whether to join a relative path, decode the supplied
assets or an empty object, check the bootstrap, build a schema and
launch. A failed operation terminates before the next request.
Rust still performs serde_json parsing and Path operations and converts
the typed configuration. This change uses startup.lsrk again. Its
earlier lib.rs sample is retained at the preceding commit.

The native generator extracts all three original entry bodies and
passes the same inputs to the actual adapter. It compares exact errors
and serialized HostConfig values. In this generator both sides use
a JSON-only bootstrap reader and return the configuration at launch.
It isolates ordering, path resolution and schema fields. It supplies
no evidence of signature or disk equivalence. The Rust vectors use the
real signed root and check where each store was created. Two additional
paths run through the supplemental launch test. The changed entry was
also challenged in the unmodified host suite. Five mutations survived
the first sample, involving missing trust and root, embedded schema selection,
equal ABI and upgrade owner checks. Additional boundary tests refused
all five. In the repeated sample 40/40 failed at the fast stage.
The combined sample has 675 refusals, five equivalents and no timeout.
The signed timing fixture goes directly through Delivery, so it
does not measure the HostSession JSON entry points.

[observed] The full host check at 3214567e49 built 17 modules.
Lean approved 2,511 sites and left 1,286 runtime checks.
Rust regenerated 581 vectors. Native O3, ASan/UBSan and Pilot
passed 673 tests each. Wasm passed 670. All 174 fixed mutations failed.
Both Cargo suites passed 126 and ignored 1. Of 124 delivery cases,
123 passed and 120 completed K calls. All 3 dependent tests called K.
The runner rejected the stock substitution, 130 single omissions and
6 targeted reply changes. Across 133 consumers, all 160 live sites
passed and every changed reply failed. Rust replay lost all 160 markers
(153 tests passed, 7 failed). Generated comparisons matched
33,000,000 inputs, 1,000,000 additional adapter seeks and both
Unicode checks over 1,112,064 scalars each. All 1,404 Linux schedules
matched, including 701 errors, 701 crashes, one success and one
cancellation. There were 4 cases with multiple directory orders and
1 matched closedir panic.

## Record owner and recovery rows

[observed] The document reader no longer receives an inspection function
or a dummy closure. The closed boot case decodes into a BootRecord slot,
then K checks the owner and updates the floor. The old floor-only entry
is now a private helper. Four DelRelease rows and 256 digest bytes let
K compare the active and healthy releases without a Rust equality test.
K returns the two booleans consumed by the existing recovery predicate.
Rust retains the serde decoder, metadata, file identity and lock objects.

The new record generator compares the two pairs with derived Eq on the
pinned private Release definition, omitting serde annotations. It checks
a separate owner and floor model, including rejected output state.
The stock open vectors flip the first, middle and last owner bytes and
reopen the unmodified owner. The first K test expected bit one for an
equal healthy pair with a different active release. The diagnostic was
laser_test_del_recovery_fields. The expected mask is two. All four
combinations are checked. The first sweep exposed missing zero-length
replacement and 383-byte header checks. The final sweep refused 40/40.
The combined tally is 675/680 with five equivalent mutations.
The signed timing fixture includes record opens and recovery checks.
For this check the prior call inventory follows the old public floor
operation to del_restore_boot. That operation calls the private floor
helper. The previous probe now exercises its caller and a second one
checks del_match_recovery. The refreshed cases file comes from the
instrumented run.

[observed] The full record check at 3214567e49 built 17 modules.
Lean approved 2,523 sites and left 1,291 runtime checks.
Rust regenerated 585 vectors. Native O3, ASan/UBSan and Pilot
passed 680 tests each. Wasm passed 677. All 179 fixed mutations failed.
Both Cargo suites passed 126 and ignored 1. Of 124 delivery cases,
123 passed and 120 completed K calls. All 3 dependent tests called K.
The runner rejected the stock substitution, 131 single omissions and
6 targeted reply changes. Across 132 consumers, all 161 live sites
passed and every changed reply failed. Rust replay lost all 161 markers
(154 tests passed, 7 failed). Generated comparisons matched
35,000,000 inputs, 1,000,000 additional adapter seeks and both
Unicode checks over 1,112,064 scalars each. All 1,404 Linux schedules
matched, including 701 errors, 701 crashes, one success and one
cancellation. There were 6 cases with multiple directory orders and
1 matched closedir panic.

## Evolution records

[observed] The live adapter now lends a slice of DelSurfaceRow values.
The first row of each manifest carries the byte store and optional game
save. Subsequent rows hold shape and outbox ranges, a sourced flag,
digest and name offset. The variable-width packet contains names only.
K validates the ranges, merges ordered keys and chooses direct or
staged recovery. VersionRange const callers and public serde traits
still require the Rust interfaces in BLOCKERS.md.

The original 65 Rust vectors remain byte-identical. Their private K
unpacker supplies rows to the same entry as the native adapter. Its
64-row test scratch is local to these fixed vectors. Native generated
inputs compare the actual projection with the stock beta and GA
functions, including errors, changed high digest bits, absent ranges,
non-ASCII names and staged manifests. A first scratch run paired the
new fault library with the earlier binding recorder and failed E0425
and E0433. Restoring the matching library fixed the comparison. The
first portable build failed LSR0107 because a record slice had no take
method. Passing and checking the used row count kept the loan bounded.
The signed timing fixture does not benchmark the OTA evolution table.

Three mutations survived the initial sample. A failing optional outbox
range, the decimal digit 9 and an empty detail slice now test the
corresponding guards. The second sample refused 40/40 at the fast
stage. Across all modules 675/680 were refused and five were equivalent.

[observed] The full evolution check at 3214567e49 built 17 modules.
Lean approved 2,510 sites and left 1,262 runtime checks.
Rust regenerated 585 vectors. Native O3, ASan/UBSan and Pilot
passed 682 tests each. Wasm passed 679. All 181 fixed mutations failed.
Both Cargo suites passed 126 and ignored 1. Of 124 delivery cases,
123 passed and 120 completed K calls. All 3 dependent tests called K.
The runner rejected the stock substitution, 131 single omissions and
6 targeted reply changes. Across 132 consumers, all 161 live sites
passed and every changed reply failed. Rust replay lost all 161 markers
(154 tests passed, 7 failed). Generated comparisons matched
37,000,000 inputs, 1,000,000 additional adapter seeks and both
Unicode checks over 1,112,064 scalars each. All 1,404 Linux schedules
matched, including 701 errors, 701 crashes, one success and one
cancellation. There were 7 cases with multiple directory orders and
1 matched closedir panic.

## Fault and telemetry payloads

[observed] K owns the numeric queue rows and cursor. A first call can
request storage at an absolute index, leaving the cursor unchanged.
The second call lends the requested page. K moves the DelEvent row and
commits the cursor together. A private test uses an index above u32::MAX.
The adapter supplies a maximum of 4,096 rows per loan. It retains heap
strings, offset vectors, typed rollback identities and reasons. Public
serde implementations and Rust ownership of this data keep the row
partial. The old Vec of whole FaultRecord or TelemetrySample values
is no longer present.

The generator compares both mixed queue implementations directly with
the stock Rust types, including all fields of drained records, cloning,
reuse, zero capacity and growth past the page boundary. An initial
release Wasm build failed with undefined symbol memmove on a whole-row
copy. Standalone probes linked eight u64 fields and failed at nine.
Four u32 fields in their original widths reduced the row from 80 to 64
bytes with no lost values. The first sweep left five survivors. Testing
a malformed queue loan and an unknown site tag reduced this to three.
The remaining edits build an unused table for zero lookups, render an
unused scratch key or compare for equality after equality has already
been excluded. The first two may cost work despite equal returned values.
The timing workload for telemetry measures tag validation only.

### Mutation records at this revision

The runner verifies all 17 samples against their inputs. Each sampled
file contributed 40 edits. The combined result is 673 refusals, seven
equivalences and zero timeouts. [Survivor notes](mutation-survivors.tsv)
explain each equivalence. The [manifest](oracle/mutation-runs.tsv)
records full pins and input hashes. No historical sample is counted as a
fresh compiler result.

| Pin | Files | Refused / sampled |
| --- | --- | ---: |
| 3214567e49 | assets, boot, collection, directory, evolution, faults, handoff, record, startup, store, transfer | 436/440 |
| 91ed8193ec | boot_bytes, files, host, lifecycle, manifest, wire | 237/240 |

The store, handoff, boot, startup, record, evolution and faults samples
changed in this round. The startup sample ran separately after the
crate-root edit and after the host edit. Assets, collection, directory and transfer
already had samples on the same compiler. The DelBlob declaration has
no executable lines and is covered by both clients' input hashes.

[observed] The final revision repeated the nine alternating signed
pairs on Linux. Median elapsed time was 10.403 ms for Rust and 14.993 ms
for the mixed build. The median paired difference was 4.828 ms.
The mixed build took longer in 9 of nine pairs. The median wait4
peak was 43,824 KiB for Rust and 43,824 KiB for the mixed build.
The telemetry, K and Rust control medians were 10.757, 5.646 and
10.794 ms. Separate GNU time samples in fresh stores gave Rust
peaks of 2,304, 2,304, 2,304 KiB and mixed peaks of
2,304, 3,072, 2,304 KiB. Combined telemetry peaked at 1,536 KiB.
The noise and retained Rust prevent any claim of K parity.

[observed] The full queue check at 3214567e49 built 17 modules.
Lean approved 2,519 sites and left 1,266 runtime checks.
Rust regenerated 585 vectors. Native O3, ASan/UBSan and Pilot
passed 684 tests each. Wasm passed 681. All 184 fixed mutations failed.
Both Cargo suites passed 126 and ignored 1. Of 124 delivery cases,
123 passed and 120 completed K calls. All 3 dependent tests called K.
The runner rejected the stock substitution, 131 single omissions and
6 targeted reply changes. Across 132 consumers, all 161 live sites
passed and every changed reply failed. Rust replay lost all 161 markers
(154 tests passed, 7 failed). Generated comparisons matched
39,000,000 inputs, 1,000,000 additional adapter seeks and both
Unicode checks over 1,112,064 scalars each. All 1,404 Linux schedules
matched, including 701 errors, 701 crashes, one success and one
cancellation. There were 7 cases with multiple directory orders and
1 matched closedir panic.
