# Clipboard port study

The first slice used Base snapshot 005 checksum.lsrk unchanged. The Rust
harness feeds the shared PNG chunk type and payload pairs, empty input,
the full byte alphabet and seeded inputs through the original CRC function.
The native optimized, sanitizer, Pilot and wasm32 replays match all 21
distinct cases. Changing the polynomial family fails the comparison.
The macOS 27 SDK caused an lld TAPI error during the first native link.
The driver uses the schema lane's installed SDK discovery for macOS 26.

The second slice preserves PNG refusal order, including a bad CRC on stripped
metadata, the length overflow case and the actual four offending bytes. The
schema comparison checks all serialized fields and ordering. K holds the
declaration in ROM. The Base 005 byte helpers and schema wire writer were
vendored unchanged. Door and doubles interface sources are preserved for
reference. The external ModuleDoor and Reducer trait remain Rust callers.

The initial CRC baseline returned identical checksums
over 7 pairs. Median elapsed time was 92.64 ms for Rust and 100.08 ms for K.
Both median peak process RSS readings were 2,064 KiB. Run-to-run variation changes the
winner. Shared load and whole-process RSS limit interpretation.

The HTML scanner keeps offsets in one private record and canonical tag
identifiers in a 256-entry stack. The caller lends one link workspace,
reused after each attribute. The expansion buffer can be retried. The
plain-text projection is compared with the original reducer's published
text for every HTML case. The 197-case checkpoint includes all shared
fixtures, malformed UTF-8, nesting over the limit, entity extremes, all tag
names and seeded mixtures. It passed in four execution modes and refused
15 mutations. Lean approved 271 sites and retained 184 checks. The first
harness compile rejected an owned chunk type where a borrow was required.

The serial writer specializes the private door to its one real binding, no
competing owner, no predicates and one capability. The only unsupported target
is tvOS. A foreground denial consumes a request id. Short, null and busy calls
do not reach admission. A failed pasteboard write still completes the pending
request. Fourteen target/grant traces, status and pointer probes and two
private checks bring the checkpoint to 231 cases with 20 mutations refused.
The native wrapper can move an opaque Box across the C boundary. JNI still
needs the VM to marshal arrays and throw. The K ABI accepts borrowed slices
with u32 lengths. No test supplies a valid allocation larger than 4 GiB.

The reducer uses typed loans for Rust enum and JSON variants, and K chooses
the input key, validates PNG integers, runs sanitization and selects the
replacement and reply. The initial state is K data. Tracker entries own
expiry and order in K. The first adapter projected platform Path components and held
PathBuf handles, preserving the first spelling on equal keys. Replacement,
missing discard, below and at expiry, and repeated destroy are covered.
The 250-case checkpoint passed with 25 named mutations refused.

## Host requests and replay scope

The first native checkpoint compared 274 Rust-derived rows and six private
checks, with 35 named faults refused. Rust supplied observations from a
held lease, a replaced generation, a directory failure followed by a retry,
and the canonical scenario. The portable replay uses the observed request,
lease, cancellation, resulting item and filename suffix. It normalizes OS
entropy and the host error string. The real tests exercise the filesystem,
borrowed-image copy counter, injected response predicate, same-tag collision
and deliberately faulty host variants. Rust still implements ModuleDoor.
The private serial writer has no externally shared state and specializes
the closed subset of that protocol. No vendored types were changed.

The packet ABI uses explicit loan sizes, byte counts and result slots. K
owns the table positions and operation order. Rust keeps typed PathBuf,
Json, DoorError and lease handles alive, supplies the random session
nonce and performs the requested host operations. Application-facing
errors use K message bytes and host OS detail. The two spill
fault seeds exist only in the test adapter. The public C status table
uses static C strings projected from K data, selected at run time by K.
The adapter projects package literals, tags and numeric limits into Rust
constants at build time. The complete schema is returned by K at run time.

## Evidence limits and fixes

The initial sample took up to four kmutate candidates per local file
with seed 1. Update 3 increased that limit to 40. Its command builds a Lean-checked wasm32 replay
of the committed corpus. A compilation failure also refuses a fault. The
separate named seeds require test failures from laser test. Three sampled
faults survived the first pass. Leaving a separator pending needed text
followed by another inline element. Dropping the plain projection's short
result needed one byte of space for two bytes of text. An extra tracker
shift needed a completely full loan. Each now has a regression. The sample
has no candidate for types.lsrk, which contains only a record declaration.

The first macOS link failed with `error: unknown target arm64e.x1-macos`.
The initial Rust PNG harness reported `expected &[u8], found [u8; 4]`.
The first multi-loan declaration reported LSR0105 because edit applied to
the first argument only. These failures were corrected before counting
results. A separate portability probe still fails with `unknown type name
'LaserArena'` in wasm32, and the native generator reports
`C only. No Rust ABI for clip_bytes.` The lane's BLOCKERS.md has the
reproducer. All actual K entries use portable scalar and slice loans.

One cost of this interface is repeated allocation on expanding HTML.
The K growth request doubles scratch capacity and reruns the scan.
Tracker insertion scans framed path keys and shifts rows. It can cost
linear time per insert and repeated removals can take quadratic time.
The checksum workload measures neither of these costs. The baseline
compared identical inputs and checksums, with K faster in three of seven
pairs. These data do not establish a performance win. Keep shipping Rust.

## First integrated checkpoint

Update 3 supersedes this checkpoint. The 274 stock rows included 124 HTML and
plain-text projections, 55 PNG streams, 21 checksums and 14 serial sessions.
They cover the 32 HTML and 13 PNG fixtures. The 10 private cases cover
loan refusal, misuse, request order, cleanup and publication. All 284 passed
under native O3, forced-check ASan/UBSan, Pilot and Node wasm32. Lean approved
377 sites and retained 236 runtime checks. The 38 named changes and all 55
sampled kmutate changes were refused. These checks sample behavior. They
do not prove equivalence of the entire implementation.

The unchanged package suite passed 33 cases in stock Rust and 33 through
the adapter. The registry passed 42 and ignored 23. Running the driver over
the installed adapter reproduced all 274 rows. A JNI-enabled host build
passed the same 33 cases. This exercises compilation of the JNI transport.
There was no Android JVM, Swift client, Linux execution or device test.
The outer interactive shell reported `zsh: read-only variable: status`
while collecting a completed run's exit code. The check itself finished
and wrote its success record. The reporting variable was changed for the
follow-up checks.

At that checkpoint the JNI bridge and deferred host payloads left ffi.rs
and native.rs partial. The first count excluded their 824 lines from the
1,043 completed source lines. Later sections describe both completions. The 1,404 test lines remain
Rust, including seed-only assertions and negative controls. Large 64 MiB
cases and real filesystem traces run at the integrated boundary. The
portable cases exercise their length and state transitions with small
buffers. No audited rung or production replacement is claimed.

## Parallel test failure

A JNI-enabled package run exited with code 101. Running the two
borrowed-cap tests together with two threads reproduced the following
failure in both stock Rust and the adapter. Both call the helper at
native_tests.rs line 741 that reuses the same process-specific
`scratch("borrowed-cap")` directory. Creating that directory removes
any previous copy. This lets one case remove the directory during the
other case's spill. The failure output below is common to both runs,
apart from the thread identifier.

```
---- native_tests::a_borrowed_png_over_the_cap_is_refused_before_it_is_copied stdout ----

thread 'native_tests::a_borrowed_png_over_the_cap_is_refused_before_it_is_copied' (189870595) panicked at modules/packages/clipboard/src/native_tests.rs:782:6:
called `Result::unwrap()` on an `Err` value: "a PNG at the cap got Err(Custom { code: \"SPILL_FAILED\", message: \"spill open: Invalid argument (os error 22)\" }) and was copied 1 time(s)"
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    native_tests::a_borrowed_png_over_the_cap_is_refused_before_it_is_copied

test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 31 filtered out; finished in 0.00s
```

The check now passes `--test-threads=1` to each package suite, including
stock Rust. All three test source hashes and all 33 cases are checked.
The registry still runs with its default scheduling. No assertions or
test files changed.

## Update 3 audit

Clipboard had no entry in the silent findings list. The joined declaration
scan found no duplicates. The implementation uses no i64 slices or floating
arithmetic. Its largest local is the 1 KiB HTML stack. Two nonliteral
comparisons now use bounded Base byte comparisons. The corpus flips each
signature byte, exercises uppercase block names, and probes both sides of
the depth and scheme limits. The first enlarged mutation sample also found
a missing exact-length apos reference. Each named entity now appears alone
with and without the semicolon.

The optimized oracle calls the pinned stock package and generated K bindings
in the same process. The first million seeded HTML documents, their plain
projections, another million malformed UTF-8 byte strings and a million PNG
streams with checksums all agreed. Of those images 280,885 were accepted and
719,115 refused. This is a seeded sample, with counts recorded by the run.

## FFI completion

The adapter no longer extracts any of the pinned implementation. K selects
whether the next action is to read a Java byte array, sanitize HTML or PNG,
publish to the caller, propagate a failed VM operation or raise a named
argument exception with a wire status. C buffer reset, consumption and
release follow the prior loan protocol. Rust implements the requested raw
storage and VM operations. The host build with JNI, default adapter and
stock Rust each passed 33 unchanged cases. The registry passed 42 with 23
ignored. The VM actions are tested as requests, without a live Android VM.
While refreshing the oracle I edited the launcher before an older capture
process finished reading it. Its shell reported a syntax error near
`then` after 306 checks. The saved file passed bash -n and the integration
run. Subsequent full runs use the saved launcher throughout.

## Native completion

Deferred calls now move a byte backing into the slot K chooses. ClipPacket
stores the discriminant, length and expiry. A read retains no payload,
and only a PNG retains an expiry. The adapter no longer holds queued Op
variants. The same descriptor drives immediate execution. K selects
visible fields, message bytes, spill diagnostics, operation names and
scenario result slots. Rust supplies process entropy, real files, PathBuf
handles, trait and shared Door invocations, the OS error suffix and physical
backing for the byte and return slots. The adapter and stock package
each passed 33 cases. The real registry passed 42 with 23 ignored.

## Declaration and reducer audit

The former adapter used serde_json to turn the K schema and initial state
into Rust types. Even though both documents are immutable and generated by
K, that assigned parsing to Rust. That revision used Base 005 pull.lsrk
unchanged. K returns ordered scalar slots, UTF-8 offsets and array lengths
for these two closed, escape-free documents. The adapter constructs external
types from the slots, including Target and TypeRef. It has no serde derives
or JSON deserializer. No caller-provided JSON document is accepted here.
The typed reducer input remains a borrowed external enum and Json values.

The projection passed all 33 package tests. A truncated array, short
table and mixed scalar array now exercise the reader. The first internal
test expected error 16 for an empty document. That value denotes EOF inside
an array, so the test now supplies an open bracket. The initial attempt to
pass a shortened mutable slice used take and reported LSR0105. take_mut
preserves the writable loan. The HTML projection now consumes a separator
at the start of the next iteration, leaving the final cursor in bounds.

## Runtime and refusal checks

The first instrumentation omitted one call and allowed an unmatched
entry to count as a refusal even when the Rust test passed. This was
circular. The instrumentation itself created the unmatched entry.
The independent reviews invalidated 19 of the 47 claimed refusals.
The corrected experiment below requires a failing Rust test.

The stock test that checks for unsafe markup is a negative control written
entirely in Rust. Its four strings are extracted from the unchanged test
and required in the HTML replay corpus. Two additional probes cover VM
requests and the order of invalid UTF-8 and length refusals. A byte string
over the limit can still have an earlier UTF-8 error. K validates windows
while retaining an incomplete suffix for the next loan. Large checksum
inputs use successive K CRC updates. The payload APIs were tested at
64 MiB and just above it, without constructing a 4 GiB allocation.

The second generated driver links stock Rust and the adapter with separate
symbol names. It compares byte API results, C output bytes, status and
reset after free, and the VM publication or exception request on the same
seeded byte streams. It exercises dispatch without constructing a JVM.
The stock Rust API supplies all expected sanitizer results.

The larger independent sample found gaps in exact delimiter lengths,
empty and full loans, refusal state, spill retry limits and private slots.
A five-word writer loan initialized to zero had hidden a mutated guard.
The new test sets the grant bit in that short loan and checks the request
counter and pending id. A closed full-size writer also has to preserve
its counter. Each equivalent survivor has a local argument in
[mutation-survivors.tsv](mutation-survivors.tsv). The sample covers up to
40 faults per local file and cannot establish equivalence for all edits.

The writer comparison drives 1,000 independent sessions with 1,000
valid strings and 1,000 invalid strings each. The oracle uses Rust UTF-8
conversion followed by the public pinned writer. The adapter receives
raw pointer and length loans at the Apple ABI. Refusal must leave the
request id untouched. Accepted calls compare the id and the result of
finishing with either outcome. The original Apple integration test also
runs unchanged in the package suite.

## Standalone audit on Update 3

The driver now takes tools and trees from the caller. It discovers a
versioned Command Line Tools SDK on macOS when SDKROOT is absent. Cargo
builds the reference examples and the adapter in a private tree. Normal,
capture, mutation and benchmark modes all write under the target
directory. The evidence and sample table in this port are exported
snapshots. A fresh check leaves both in place.

The coverage check enumerates the pinned source directory, enforces one
row per path, counts newline bytes, checks the K file list and hashes
the Rust test modules. The previous Door session snapshot changed on
merge. It was replaced byte for byte from the merged tree. Door and
Doubles remain external interfaces at the integration boundary.

The tracker now reports its visible handle count through K at run time.
A count must fit the expiry storage before conversion to an index.
Likewise, both queue cursors must be ordered, even and within the loan.
Removing the empty tracker guard initially survived because insertion
requests space on either path. An empty sweep distinguishes that guard.
The first parity expression reported LSR0010 until the bitwise result
was parenthesized.

The reducer accepts typed JSON values. Projecting an entire oversized
PNG array into an equally long u64 slice could reach the ABI width limit
before the proper refusal. The adapter now lends such arrays to K in
windows of at most 65,536 values with the original u64 count. A
non-byte anywhere wins over the size error, as when Rust collects
the values into an `Option<Vec<u8>>`. A synthetic 2^32 count and a malformed
value in the second window cover this without allocating billions of
JSON values. An unknown operation remains unknown when only its first
32 bytes are lent because every recognized name is shorter.

I extracted the full repository at `5862a07b0` with git archive into an
empty directory. Both Rust path variables were unset for the native
and wasm32 build. The full run used the pinned tree and fresh private
cache and target directories, with no lane environment path in the
driver. The 66 port files retained their hashes, modification times, file
modes and inodes across the check. Capture regenerated all 305 rows
byte for byte. The
[archived benchmark](oracle/archive-baseline.json) matched checksums
in seven alternating pairs. Median elapsed times were 77.14 ms Rust
and 79.70 ms K, with median peak RSS of 2,064 KiB for both.

## Superseded result on Update 3

The archived run used compiler `2f0700f0` and
`rustc 1.100.1 (20ddd0171 2026-11-25)`. Lean approved 579 sites and kept 319
runtime checks. The archived implementation built again without the
Rust checkout and with an empty cache. All 305 stock vectors and
26 private tests passed in each of four modes. The stock corpus
included 147 HTML inputs, 63 PNG streams, 21 checksums and 14 serial
sessions. The adapter matched all 305 stock rows byte for byte.

All 46 named faults produced a test failure. The separate sample
ran kmutate on 17 local files. It refused 496 of 502 changes, with
6 equivalent edits and no timeouts. The three package runs passed
33 tests each and the registry passed 42 with 23 ignored.
Of the original package tests, 32 reached K directly. Only 28 of 47 omissions broke a test. The 19 unmatched
completions did not demonstrate that the result mattered. No real Android VM, Swift client or Linux host was exercised.

Both independent reviews refuted this checkpoint. Five implementation
rows were reopened. See [AUDIT-RESPONSE.md](AUDIT-RESPONSE.md) for
the corrections and the new evidence.

## Independent audit corrections on Update 5

Both reports identified the same path collision and false-positive omission
gate. The later review also found an untested saturation boundary. The
[response](AUDIT-RESPONSE.md) relates each finding to its reproducer and
the check that covers it. Stock capture added four path traces, two HTML
inputs and five PNGs before the implementation changed. All four path
traces differed on the old adapter. The remaining new inputs distinguish
faults in otherwise correct code.

The Unix path helpers in tracker.lsrk replace the component-order behavior
of std::path. There is no flattened delimiter. Rust lends raw bytes for
only the handles K requests. Links are offsets into a growable six-word
node table, with two expiry words, two children, parent and height. The
header reserves a free list, a cursor and a handle-move request for a
two-child removal. A sweep walks in order. After replacing a node with its
successor it examines the transferred expiry before advancing. Rebalancing
keeps node identities stable. The host retains backing at the high water
mark until the tracker is dropped. The stored order is Unix-specific and
was exercised on macOS. No Windows prefix rules are implemented.

A million raw Unix path pairs including invalid UTF-8, embedded zeroes and
repeated separators agreed with Path::cmp. An 8,192-step mixed trace
matched stock, including replacement, expiry above 2^32, discard, exact
spellings and destruction. Five release runs per size compared descending
inserts. The 3,000-key medians were 0.805 ms Rust and 0.767 ms through
the adapter. The adapter took longer at the other three sizes. Results
are workload-specific and the host is shared.

The new omission gate needs a failing test from a passing baseline on
each generated clipboard entry. During a separate challenge I returned
the pinned Rust CRC and plain text after calling K. Each altered adapter
failed the audit with an accepted bypass on its respective test. This
also runs as a pair of controls inside the normal check. Completion counts
remain in the evidence only to identify which cases exercised each entry.

The refreshed vendor copies match all 13 published dependency files,
including five Base 006 sources. I archived the port and published Base
snapshot at 346f08b88 with fresh output and cache directories. With both
Rust tree variables unset it produced the native and wasm32 libraries.
A deliberately edited pull.lsrk in that archive failed the freshness gate.
After restoration the source file digests matched. The Update 5
CRC baseline produced identical checksums in seven
alternating pairs. Median elapsed time was 87.42 ms Rust and 91.50 ms K.
Median peak process RSS was 2,048 KiB on both arms.

The separate owner probe now gives an explicit diagnostic that wasm Arena,
Pool and Handle values stay inside a call. Native code exposes a C entry
with no Rust Arena binding. The package uses caller slices and ordinary
K growth requests. This leaves zero package lines blocked.

## Integrated result on Update 5

The previous full check used K 91ed8193, Rust 1.100.1 and Exact3
fa6a2bcc. The join produced 151 distinct names. Lean approved 644 sites
and retained 400 runtime checks. All 316 stock vectors and 27 private
tests passed on four execution modes. The stock and adapter vector
streams matched byte for byte. All 50 named faults failed tests.
The independent 17-file sample refused 494 of 502 changes. The other
eight are equivalent. The separately tested manual trim change is also
listed in the survivor table.

The six generated comparisons each ran one million cases. The public
driver repeated HTML, invalid UTF-8 and PNG through the byte, C and VM
dispatch paths and checked one million valid and one million malformed
serial writes. The three package runs passed 33 cases each. Both registry
runs passed 42 and ignored 23. Thirty-two original cases directly called
K. The Rust-only detector supplied four strings for the K replay. The
instrumented comparison ran 11 extra probes and found a failing test for
all 47 bypasses. Tests exercise requests up to the JVM boundary. No live
Android VM, Swift client, Linux host or 4 GiB loan was exercised.

Seven complete implementation files cover 1,867 physical Rust lines.
Three replayed test files cover 1,404 lines. All ten rows reach rung 3.
The subsequent independent review confirmed all ten rows.

## Follow-up audit on Update 7

The reviewer found two edits that escaped the fixed replays. I repeated
the edits on both corpora. Discarding the high expiry word of the AVL
successor passed all four previous tracker traces and failed three of
seven current traces. Moving the PNG payload limit by one passed all 68
previous PNG cases and failed two of 73 current cases. The short IHDR
now tests the exact failure the reviewer observed. The unmodified K
already agreed with Rust. See [the response](AUDIT-RESPONSE.md) for the
inputs on each side of both limits.

An adapter returning stock Rust CRC above 64 bytes passed the old omission
check. It failed the new check on the first long vector, 256 bytes.
Calling K and then returning the Rust answer also failed. An independent
test for each input prevents the short vector from hiding a long fallback.
The controls at 64 and 65 bytes distinguish a missing call from an ignored
result. This check covers the pinned lengths. It cannot exclude every
possible data-dependent substitution.

Each invocation of Laser names one test file. The new report check
compares every name and status with the source. I exercised it on the full
replay and both changed fault suites. For the old and new suites of both
faults it also rejected all 16 altered reports with a missing test, an
invalidated entry, an unrun case or a different path.

K 3214567e built both targets from a clean archive with only the port and
Base 007, empty caches and both Rust tree variables unset. The separate
owner probe still reports the portable ABI restriction described above.
The package uses slices. All 13 vendor files match the merged sources.
The three renewed Door and Doubles files describe adjacent modules and
do not participate in the joined library.

### Integrated result on Update 7

The [recorded run](evidence.json) used K 3214567e, Exact3 fa6a2bcc
and rustc 1.100.1. The joined program still has 151 distinct names.
One more check was proved by Lean than on Update 5.

Lean approved 645 sites and kept 399 runtime checks. All 334 stock
vectors and 27 private tests passed on native O3, ASan/UBSan, Pilot
and wasm32. The adapter returned the same 334 rows byte for byte.
All 52 named mutations caused test failures.

The six generated comparisons each matched Rust on a million inputs.
PNG accepted 280,885 and refused 719,115. The public byte, C and
VM dispatch tests repeated the HTML, PNG and malformed UTF-8 comparisons.
Serial writes matched for one million valid and one million malformed
inputs. The tracker trace matched on 8,192 mixed steps. For 3,000
descending paths the median was 0.345 ms in Rust and 0.997 ms through K.

Stock, adapted and JNI-enabled package runs passed 33 tests each.
Both registry runs passed 42 and ignored 23. All three test file hashes
matched. Of the original tests, 32 called K directly. The markup
detector supplied 4 strings to the replay. The audit ran 42 extra probes.
Skipping each of 47 entries made a test fail with exit 101. All
31 isolated CRC inputs also failed individually when K was skipped.

The independent sample spans all 17 local files. CRC, PNG and tracker
had new vectors and their 82 sampled edits ran on 3214567e. The
14 unchanged files keep 420 outcomes from 91ed8193. Across both pins,
494 of 502 edits were refused. The 8 survivors have equivalence
arguments in mutation-survivors.tsv. There were no timeouts. The sample
can count a build failure as a refusal. The named mutations require
test failures.

A second run of the sample selector in an archive with both Rust tree
variables unset reused all 17 records and produced byte-identical results.

### Timing and memory

Seven alternating CRC-32 pairs, each processing 8,192 × 4 KiB, gave
identical checksums. Median time was 85.79 ms for Rust and 109.71 ms for K.
Median process RSS was 2,064 KiB for Rust and 2,064 KiB for K. This
shared-host measurement covers only CRC and its ABI overhead.
See [the paired measurements](oracle/baseline.json). The median K time
was higher for both CRC and the 3,000-path trace on this run. All coverage
rows remain at rung 3. No shipping change follows from the measurements.
