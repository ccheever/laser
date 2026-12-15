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

[observed] The merged checkout at 9a723f226 supplies the K verifier.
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
A separate symbol prefix prevents collisions. SHA-512 is copied from
data/crypto. The direct cases include a genuine and a mutated signature,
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
missing assets and decimal name boundaries supply 30 vectors.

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
the change. The current check has twelve startup mutations.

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
time. Rust owns the live handle slots and applies K's index to the list.

[observed] Snapshot 001 of base supplies text comparison in the fault
identity check. The tracked copy is unchanged. The joined scratch file
expands tabs to two spaces after the compiler reported
`K line 167: mixed indentation. Use one tab or two spaces per level throughout the file`.
The native-only vector helper in 001 is unsuitable for stored handles
and the Wasm replay. Snapshot 005 now includes JSON events and one-shot digests. The events do not supply the typed serde interface or its errors. The transfer protocol needs incremental SHA-256 compression.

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
| Local K | 2,431 | All non-vendored product files |
| Borrowed K | 1,587 | Trust, SHA-512 and base 001 text |
| Driver Rust | 3,591 | Includes both delivery and trust fragments |
| Driver Python | 642 | Installer plus inline Rust replacements |
| Integration and timing helpers | 496 | 242 Rust, 254 Python under adapter |
| Remaining oracle and runner | 3,152 | 1,097 Rust, 1,579 K, 457 Python, 11 JavaScript and 8 shell |
| Matching original delivery lines | 2,069 | Of 4,404 physical source lines |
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
digest arrays and variant payloads used here. The early native arena experiment
returned an unsafe scalar. On 2f0700f0 the result has only a C declaration.
The Wasm build also lacks an owner ABI.
One test scanning 64 MiB exhausted Pilot fuel. The direct bounds cases
therefore separate size checks and smaller payload tests. Some remaining
work is implementation effort rather than a demonstrated language limit,
including the JSON codecs, other helper decisions and wider replay.

## Additional audit checks

[observed] The merged compiler is 2f0700f0. It supersedes 378c10b8.
The lane findings list had no delivery entries. I inspected the K joins
for duplicate declarations, undeclared calls, nonliteral eq_at needles,
f32 arithmetic and Slice[i64]. None needed a correction. The 16,480-byte
trust reply buffer was the largest fixed scratch object found in the
local replay. The actual Wasm runs execute that path. The source join
rejects duplicate names and the new compiler checks calls. The new
cross-module support does not yet replace the lower-k step for std SHA-256
and UTF-8. No cache invalidation or toolchain substitution is required.

[observed] The seeded native comparison uses public stock calls for
hex encoding, hex decoding, origin validation, telemetry attributes and
Format-7 admission. The last compares complete Result values, including
the refusal string. The generator extracts the private asset path
predicate and the expression decoding a 17-byte marker from the pinned
source into the Rust oracle. The directory filter compares opaque bytes
with the two navigation names. Receipt length compares eight bytes with
u64::from_le_bytes. These last two controls use Rust primitives. Each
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

[observed] An early external sample left five asset, four transfer, nine
file-protocol and two collection mutants alive. Tests now exercise
snapshot EOF, missing leases, decimal output exhaustion, invalid job
shapes, stale completions, cancellation, snapshot read branches, cleanup
boundaries, staleness during handoff, empty traversal and zero-length
digest union. The first five samples under oracle/*.kmutate.tsv reject
40 of 40 in each of collection, directory, files and transfer, and
38 of 40 in assets. Neither remaining edit changes the output.
At the exact end, saturating the span and subtracting the equal endpoints
both give zero. Clamping a window already equal to its limit leaves the
same limit. See [the survivor log](mutation-survivors.tsv). Samples
are distinct from the fixed mutations in the full runner and do not
establish exhaustive branch coverage.

[observed] The other twelve delivery implementations were sampled in
copied joins against the committed answers using the Wasm sample mode.
Initial runs accepted 136 of these 480 edits. The new tests exercise
stale completion IDs, ordering, interrupted operations, invalid key
offsets, rollback summaries, offline clocks, optional ranges and
exactly fitting buffers. A test used the reserved binding name `out`
and failed with LSR0002 before sampling. The corrected host join passed
before seeding. An interim inventory check also correctly rejected the
incomplete set of sample files while host and faults were still running.

[observed] The final 17 logs list 674 refusals among 680 changes with
no timeout. Two store and manifest edits leave the successor and the
version floor unchanged. Two wire edits reject at the end of the buffer,
where a subsequent capacity check already refuses. These four and the
two asset edits are documented individually. The 12 unchanged vendored
dependency files were checked against their originals and are outside
the local sample count.

[observed] All product modules and the test runner came from an archive
of cb099bbf2. The 157 delivery files had unchanged checksums after
the full run. Only Rust oracle code extracts reference definitions. The
K build reads committed K, the checkout's standard library and the
committed answers. Generated files go under CARGO_TARGET_DIR. On Darwin
the byte-name test uses the same Rust filter in memory and marks the
non-UTF-8 disk probe unrun. The Linux injection matrix uses strace. I
had no macOS arm64 host to test these portability changes.

[observed] Count conversion uses checked u32 conversion in the driver.
The native probe checks the maximum representable count and its successor
without allocating a four-gigabyte array. Fallible count paths return
InvalidInput. Some typed packet builders still use checked unwrap or
expect when the public carrier has no size refusal. An oversized packet
can therefore fail at that boundary. The comparison does not establish
Rust parity for arbitrarily large typed values.

## Paired timing and memory

[observed] [Current samples](oracle/paired.txt) on 2f0700f0 and Rust
1.100.1 gave median elapsed times of 26.464 ms Rust, 13.924 ms K and
32.859 ms Rust control. The combined process peaked at 18,432 KiB.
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
| Median elapsed | 38.691 ms | 69.610 ms |
| Range | 24.229–71.596 ms | 50.954–95.786 ms |
| Median peak RSS | 19,200 KiB | 19,200 KiB |
| Successful runs after warmup | 9 | 9 |

The median within-pair increase was 16.541 ms. The wait4 high-water
mark can include memory inherited from the Python launcher before exec.
These equal readings cannot resolve the memory used by delivery itself.
A [separate Linux measurement](oracle/linux-rss.csv) with GNU time
(`command time -f %M` on each release executable) measured 1,536 KiB
for the combined telemetry run and 2,304 KiB on all three launches of
each signed arm. Each launch used a new working directory and TMPDIR.
An initial manual measurement reused the reference store and returned
`Err(Quarantined)` for the next launch. The paired runner always uses a
fresh directory. Other lanes and the trace checks were active. The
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

[observed] The portable check at compiler 2f0700f0 and Rust fa6a2bcc passed
17 module builds. Across those builds 2,113 sites were approved and
965 remained checked at runtime. There were 389 Rust-derived vectors,
60 additional private checks and three tests from linked Beam sources.
All 452 tests passed on native O3, native ASan/UBSan and Pilot. All
449 exported delivery tests passed on Wasm. All 131 seeded changes
were rejected by a failing test. The internal K controls above include
test-only probes and are separate from the ignored upstream Rust mutation
driver and from the external 680-mutation sample.

[observed] The standalone run from a git archive with RUST_TREE unset
built 17 native libraries, executed the 449 exported tests on Wasm and
passed all 452 tests across the same joins on the three Laser arms. All
12 vendored K files matched the corresponding source snapshots. A separate
64 MiB one-shot probe still reported `Trap(FuelExhausted)` in Pilot.
An exported arena still failed in Wasm clang with `unknown type name
'LaserArena'`. These probes are outside the passing product suites.

[observed] The two Cargo suites each reported 126 passing tests and one
ignored. The filtered subprocess repeat is excluded. Replacing the mixed
result with the stock run failed the call audit. Omitting any of 120
expected entries from the observed set also failed, with all the other
entries present. The evidence records completed calls for each dependent
test and preserves the per-case delivery log. Those include three exact-apple-delivery tests. In delivery,
120 of 124 declared tests completed a recorded K call. Three clean-machine
cases returned before using their absent fixtures. The ignored seeds
driver compiles patched Rust. The helper module has no cases. Three test
rows have focused rung 3 evidence, one has a rung 2 replay and seven have
mixed native replay with only a conservative rung 1 claim. No source
file has received independent review.

[observed] The named-thread observations include 14 of the 15 exported
asset functions, 11 of 14 collection functions, eight of ten directory
functions and all four transfer functions. Calls inside K are invisible
to that instrument. Windowed reads call del_read_asset, retention calls
del_retention_length, the set operations call del_keep and del_digest_name,
and directory traversal uses del_entry. The fallback del_ancestor is
tested portably. Of the eight exports in files.lsrk, six were recorded
in these runs. The two missing ones, del_bundle and del_lookup, serve
host.rs, which remains partial.

## Final signed comparison

[observed] 1,404 compared schedules passed. The runner paired one
successful signed journey and one callback cancellation with 701
single EIO faults and 701 process deaths. Each side ran a fresh
restart and retry. The ordinary launch had 701 foreground calls and
98 restart calls. Cancellation returned StaleRelease after 491
calls and made 60 on restart. Six schedules required matching multiple
directory orders. One injected error triggered the same closedir panic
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
