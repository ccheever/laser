# Toolchain port study

## Thin slice

The first workload is successful unsigned device validation of the
56-byte Mach-O from payload_tests.rs. Each optimized binary runs 500,000
calls per sample with an opaque input and checks acceptance each time.
Record seven alternating Rust/K pairs, an extra Rust control per pair,
inner elapsed nanoseconds and per-process high-water RSS in bytes.
This measures the public payload call, including K's generated binding.
RSS includes startup. Treat all samples as a baseline only. The planned
bootstrap pack-and-verify benchmark depends on the archive group.

The shared declarations are flat integer rows. Native imports avoid
duplicating these in each job. Private helper calls are joined in
payload/order. The host lends immutable bytes and a private output loan.
K checks command boundaries, platform and signature policy and writes
the exact first reason and remedy. Discard undersized output and retry.
The oracle reuses the pin's test input constructors in scratch. It calls
unmodified Rust for answers, and compares those answers with committed
vectors before replay. No dependency stand-ins in this slice.

[Initial samples](oracle/initial-bench.txt) on macOS arm64 gave a median
of 3,660,833 ns in K and 2,529,250 ns in Rust. Peak RSS was about 6 MB
for either arm. The binary links both implementations and the allocator
was not instrumented. The control varied and these data cannot establish
shipping parity. Initial 73 vectors agreed in all three arms and Wasm.
Six seeded edits changed an observed answer. Lean certified 66 of 95
sites in the native graph. The other 29 retain checks.

## Apple containers and Windows

The 288-vector replay passed three arms and Wasm with 393 of 662 native
graph sites approved. Six mutations cover the older thin-image slice only.
The newer parsers keep fixed stack state. They check every fat slice extent,
including foreign entries, and back PE entry points with executable section
data. A BSD member retains the enclosing file offset for diagnostics. The
native shared XtcSpan import works without a second declaration. Base 005
supplies integer parsing, UTF-8, whitespace and formatting. The API's
unchanged Unicode escape table is joined for debug printing. No platform
loader is called. DLL answers come through Rust's directory API.

## ELF

K checks ELF64 program headers, resolves dynamic tables through the first
covering load, then validates every needed string before runpaths. It
remembers a policy error while continuing to look for a higher priority
string error. A second header scan replaces a growable load vector.
Separating the two string passes also restored Lean certification after
a nested loop failed. The native graph approved 503 sites and retained
321. All 459 vectors passed the three arms and Wasm, including bad table
extents, conflicting policies and malformed strings. The following sections
record the later integration and extended mutation runs.

## Directory walk and platform checks

The current slice replaces payload.rs on Unix. K owns binary dispatch,
path and target admission, file mode interpretation, sorted depth-first
visit order, first refusal, mobile counts, cleanup and publication. It
requests a larger initialized stack before consuming the next directory
entry. Siblings share a prefix, so byte order on these Unix names matches
the reference's per-directory path order. Reverse insertion makes the
smallest sibling the next pop. The tradeoff is quadratic insertion work
for an ascending large directory. All names remain in the pool for one
job. K discards file bytes between requests. The caller owns physical
buffers and the single outstanding OS iterator, performs each requested
operation once, and translates the static error code and UTF-8 output
to Rust. No signing, compression or network work is credited here.

XtcSpan and XtcLoad use sibling imports from the frozen types file.
The compiler's public call boundary takes scalars and slices. Joining
the API in its own module keeps its private tc_Writer and tag helpers
together. The K facade in payload/policy.lsrk packs an API row for
target parsing and calls the vendored component and target rules. Other
private payload helpers are assembled in payload/order. The snapshots
were byte-compared with the coordinated tree at aa1a78cb3. No external
crate stand-in is used for this slice. The local counterparts of helpers
in toolchain/src/lib.rs are the UTF-8 and separator checks in
xtc_stat_entry, the WebBake entry and executable tests in xtc_file and
the Unix link test. Reconcile these with the archive group when it
lands. Endian reads, Apple container interpretation, ELF lookup, PE
ranges, extension parsing, the DFS stack and byte diagnostics are K.

## Evidence and limits

The inventory check matches all 46 paths, their pin line counts, single
owners, dependency order and shared declaration digest. The native graph
has 1,901 Lean-approved sites and 910 residual sites with checks retained.
The Rust oracle reuses the fixture constructors and the PE images in
payload_tests.rs. It calls stock public functions, including directory
verification for DLLs. The 459 binary and 60 directory answers include
exact refusal text, remedies and target-versus-payload codes. They
match the native adapter, Wasm and three-arm replay. An additional K
test checks short loans, invalid tags and UTF-8, ticket integrity,
unavailable slots, cancellation, cleanup and injected host errors.
The synchronous Rust verifier exposes no cancellation or progress
trace. The scripted requests check the expected operation order and
final Rust result. They are not observed Rust syscall traces.

The live host pairs cover missing and non-directory roots, a Unix
socket, an ancestor link, growth through 96 siblings and the first
sorted refusal. APFS rejected creation of the byte name bad-ff with
`Os { code: 92, kind: Uncategorized, message: "Illegal byte sequence" }`.
The host record marks this case unavailable. The K test supplies the
invalid byte directly. On filesystems that permit that name the
native comparison runs too. The mixed-case fixture originally disagreed
at test_xtc_directory_23 because the host retained Rust/Bin when a
second entry used rust/bin. Separate fixtures exercise both spellings.
No stock assertion was changed.

The Unix adapter uses read_dir, iterator next, drop, symlink_metadata
and whole-file read. It supplies raw Unix mode, length and OS error
strings. The job and bytes must fit u32 indices, including retained
names and the current file. Real allocation failure in the Rust buffer
provider can abort. K's injected growth error checks cleanup only.
Windows reparse-point and wide-name handling require a Windows driver
and run. PE vectors on macOS give no Windows filesystem evidence.
The initial Mach-O benchmark does not price this walk.

## Mutation results

All 26 [targeted edits](oracle/seeds.json) built and were rejected by
output comparisons or the private protocol test. Each Wasm mutation
is compiled separately. A failed build cannot count as a comparison.
The [sampled sweep](oracle/mutation-sweep.tsv) used seed 1, one worker
and six edits in each of the eleven payload files. Of 66 samples,
63 were refused, none timed out and three were equivalent. The two
PE guards reject through a neighboring check with the same tag. The
other edit enables escaping on fixed ASCII component names. See the
[line-by-line reasons](mutation-survivors.tsv). Early survivors led
to tests for invalid binary kinds, the longest supported target and
one extra byte, the mobile counter, simulator signature directories
and malformed completion offsets. The sample is not exhaustive.

## Timing follow-up

The [expanded graph samples](oracle/expanded-bench.txt) repeat the
initial optimized workload with the directory policy linked. Median
times for 500,000 calls were 7,232,209 ns for K, 10,108,291 ns for Rust
and 2,796,958 ns for the repeated Rust control. The three median RSS
values were 6,012,928 bytes. K was slower than Rust in the initial
slice. The large spread between the two Rust runs on the shared machine
makes the later ordering inconclusive. No end-to-end speed claim.

## Integration

The stock test export initially failed at
hourly_origin_retains_complete_records_and_shared_parts with
`fatal: not a git repository (or any of the parent directories): .git`.
pack_test.py enumerates tracked sources. A scratch Git index restored
that input. All 96 stock tests passed. In the overlay, the adapter
replaces only payload.rs and adds the generated binding module and
link instructions in scratch. All other Rust implementations remain.
Eight of nine tests in payload_tests.rs called K. The last test,
seeded_archive_limit_covers_tar_and_gzip_bytes, calls only the archive
group's compressor. The test file stays at rung zero.

A supplementary `cargo test --offline --locked --no-fail-fast -p
exact-static-web --features packed-toolchain` run against the earlier
payload overlay exited 101. It passed 1,041 tests, failed 46 and
ignored 250, with no observed payload calls. [Failure excerpts](oracle/web-failures.json)
cover every failed test. The output includes missing bin/esbuild,
missing node_modules/playwright-core, differing publication hashes
and a counter.brotli size of 495. The tools were not installed and
the hash and size mismatches have not been attributed to a cause.

The default dependent is exact-cli, which directly imports
exact-toolchain and enables the packed web feature. The first CLI run
passed 152 tests and failed 15. Fourteen failures contained
`path must be shorter than SUN_LEN`. A rerun of the unmodified renamed
executable test still failed under a 60-byte temporary directory and
passed under a 55-byte one. The driver now passes the caller's shorter
scratch temporary directory for CLI sessions. The remaining diagnostic
fixture expected "The candidate failed the persisted-state compatibility
check" where cli/src/ops/release.rs produces "The candidate failed the
compatibility check". This diagnostic lies outside the payload module.
The [CLI excerpts](oracle/cli-diagnostics.json) retain these failures.

Building in a new scratch target with RUST_TREE unset gave the same
1,901 approved and 910 residual sites. All generated bindings and
native objects remain outside the port. Group contributions for storage,
transport, signing, archive, client, catalog, origin, rotation and publish
were absent at the coordinated head. Their 44 files remain uncredited.

The same fixture failed without K. Running
`cargo test --offline --locked -p exact-cli --test fixtures` in the
unmodified Rust export exited 101 with zero passed and one failed.
The failure at cli/tests/fixtures.rs:237 showed the same two messages.
No test or fixture was changed. The pinned Rust mismatch prevents a
clean dependent result even when the session temporary path is short.

The final short-directory run passed all 96 exact-toolchain tests with
120 recorded K calls. In exact-cli, 166 passed, 1 failed and
0 were ignored. All 14 socket-path failures cleared. The sole
remaining failure was the same pinned diagnostic mismatch. The
dependent recorded 0 payload calls. The full launcher correctly
returned a failure, with the successful differential results retained
in [evidence.json](evidence.json). No file earns rung 3.

## Storage and the combined build

The runner checks each vendored base file against the published snapshots.
Both direct and transitive copies now match 006. The two-module probe
passed all 26 declarations by value, checking every field at both calls.
See PLAN.md for the boundary and the lane blockers for negative probes.
The linked runner preserves failing group and Cargo outcomes separately.

In the first storage replay Lean approved 266 sites and left 128 checked.
The 133 vectors and one cleanup test passed all three arms and Wasm. The
first mutation run found a misspelled edit target in the seed list. After
correcting the target the same replay refused all 13 edits. Native reads
compare the complete Rust result, while their stored request traces are
observations of K, useful for regression testing only. There is no Windows
host result. K owns the time conversion of the reference timestamp helper
on synthetic tick counts. Rust still owns the NT calls and marker serde.

## Generated comparisons and cache publication

The byte generator starts from the stock fixtures, crosses image
fragments, perturbs fields, saturates lengths and offsets, replaces
byte ranges, varies paths and injects non-UTF-8. It compares the
complete result for one million inputs per policy on four host targets,
Android, two iOS binary kinds and two unsigned policies. All nine million
matched. DLLs reached solely by directory traversal have fixed host
comparisons. The generated suite does not create a million directories.

Storage matched five million generated inputs split evenly between
scheme recognition, origin checks, record serialization and both public
confined reads. K quotes both paths with the shared JSON writer and
drives ignore-rule creation, record publication and cleanup. The first
overlay after these changes reached K 4,150 times in storage and 120 in
payload. All 96 toolchain tests passed. The CLI hit storage twice, with
166 passes and the same one diagnostic failure. A nested Python launcher
also supplied an incompatible default SDK to the storage child. The
launcher now passes the selected compatible CLT stubs to each child.

In isolation the cache installer and storage built with 840 Lean-approved
sites and 480 residual checks. A fresh harvest matched 161 vectors, 22
pairs of app directory snapshots and 75 install comparisons, including
name collisions, private writes, modes and losing a rename race. All
three arms and Wasm passed the 161 cases and private tests, including
simulated sync failures before and after publication. The replay refused
25 targeted changes. Follow-up kmutate runs refused 35 out of 36 sampled
changes after adding missing edge cases. The sole equivalent boundary
change is in mutation-survivors.tsv. The cache marker serde operations,
verification of the manifest and file hashes, and collection of metadata
still run in Rust. There is no Windows execution claim.

## Directory identities and completion markers

A traversal of the written path and a traversal of its canonical
ancestors serve different purposes. The former follows one link at a
time, checking every lookup directory. The latter determines nesting.
The K jobs matched 982 stock comparisons, including the complete order
of device and inode pairs. A generated million no-link paths also
matched every successive metadata and link-read argument.

The marker reader takes JSON events directly, accepts map and sequence
forms and skips discarded fields without going through a Value tree.
It refuses duplicate struct fields but keeps the last occurrence of a
file name. SHA-256 is from the unmodified base module. The Rust harness
uses the original derives for independent answers. The disposable cache
adapter uses K for both directions. The separate archive Manifest type
still runs through the original Rust decoder.

The seven storage generators now include a million markers, with
accepted records compared in both directions and malformed bytes
compared for refusal. The first 214 fixed cases passed three arms,
Wasm and 40 targeted edits. The first Wasm build of the test itself
hit the Lean cutpoint limit. Moving row packing to a separate helper
with an order-slice loop resolved it. Two more fixed cases for empty
unknown keys and negative timestamp fractions brought the replay to
216. Of 60 sampled edits to the ten storage modules, the two equivalent
boundary edits are explained in mutation-survivors.tsv.

The direct marker overlay passed all 96 toolchain tests and exercised
all 30 K entries. Its CLI run passed 166 and failed only the previously
reproduced diagnostic fixture. The stock disagreement remains blocking.

## Windows and the limits of the host measurements

The Windows directory visitor ran as the original Rust body over
simulated regular entries. Fifty-six cases check executable suffixes
and signed tick values including both i64 extremes. Five more cases
use actual std::io errors to compare the original classification rule.
The K job separately checks borrowed and owned handles, absence,
cancellation, stale replies and release ordering. Its private tests
do not establish behavior on Windows. The NT identity, lock stream,
private ACL and reparse operations are missing from the filesystem
dependency and cannot be executed on this host.

With the directory walker on Unix, 25 additional live comparisons
matched. The combined overlay reached all 31 required K entries across
49,957 calls. The main suite passed 96 tests and the CLI passed 166
with the same one failure. Adding the Windows decisions brought the
independent storage run to 277 fixed comparisons, one private suite,
1,436 approved sites, 750 residual checks and 50 refused targeted edits.
Across 72 sampled storage changes, 70 were refused. Both equivalents
are recorded. The stale-ticket control uses a nonzero returned handle
so the input cannot also fail an unrelated validity check.

## Cache admission

The Unix adapter now asks K to compare complete stamp arrays, select
the first listed-file discrepancy and write its text. A nine-word job
orders the marker and directory reads, digest observations, manifest
validation and per-file checks without a retained archive. The transport
reader, archive Manifest decoder and validator remain the corresponding
Rust interfaces. Map storage is supplied by the adapter.

The differential harness extracts fast, listed and without_archive from
the pin. It exercises each directory twice for a total of 40 pairs and
checks all fields of the result or refusal. Sixteen ordered manifest
tables and three error strings bring the fixed storage replay to 296.
The private suite steps a two-file success, all twelve failure cuts,
empty and unmatched markers, wrong digests, a stale completion and
cancellation. All six sampled admission edits were refused.

The first combined Cargo attempt at this boundary passed all 96
toolchain tests with 49,936 completed K calls across 33 symbols.
xtc_admit_step did not occur in that suite. The audit therefore also
fails the toolchain integration even though the independent oracle
reaches that symbol. CLI returned 101 with the same one failed fixture
and 166 passes. Neither result advances the rung.

The isolated graph received 1,494 Lean approvals and 764 residual
checks. All 60 targeted Wasm edits failed a comparison. The cumulative
sample now has 76 refused edits and two equivalents out of 78.

## DLL and file selection comparisons

The binary generator adds one million DLL inputs to the original nine
million, preserving the earlier generator sequence. The Unix directory
oracle still tests DLL fixtures through verify_directory. For the
generated cases, the harness extracts verify_windows_image and its
helpers unedited into a private Rust test module, so the million cases
need no filesystem writes. Rust and K agreed on 368,338 successes and
631,662 refusals including code, text and remedy.

An additional million generated file selections run the exact match
from verify_walk over borrowed path, bytes and metadata. The Rust
oracle intercepts calls to the downstream parsers to report which one
was selected. It invokes the original metadata, native magic, managed
command and executable helpers. K returns the corresponding selection
or rejection through xtc_file. All ten parsers, metadata skip and the
four direct file refusals occurred. This is a branch comparison only.
The separate live tests still cover directory enumeration and errors.

## Marker-last installation

A K job now selects each write in the install sequence, then requests
stamp collection, encoding and exclusive publication. Twelve live
comparisons cover an empty payload beside the manifest, large and empty
files, name conflicts, an existing completion, incomplete directories,
Unicode and an unexpected link. Both visible trees and refusals matched.
Before comparing the two trees the oracle verifies each stored stamp
against the file that produced it. The two runs necessarily get distinct
inode numbers and timestamps. All six new sampled faults were refused,
bringing the storage sample to 82 refusals and two equivalents in 84
attempts. The 63 targeted changes also failed their assertions.

## Independent control for skipped calls

The runtime audit records a K entry only after a successful return.
Its set of required calls is fixed separately from the source of the
adapter. For the negative control the check now compiles two sets of
generated bindings in a scratch executable. One is the same instrumented
file used by the integration workspace. The other returns a successful
default value at the start of each required binding. A positive run
must reach every selected symbol exactly once. Omitting each in turn
must report precisely that symbol missing. Omitting all must report
the entire set. This checks the call detector. It adds no observations
to the unmodified test suites or their coverage counts.

## Compiler 9d7587d8

The first joined graph on this pin, including the cache tree job, had
3,187 Lean approvals and 1,485 residual checks. The toolchain tests
completed 50,123 K calls to 34 of 35 symbols with 96 tests passing.
The only missing call was xtc_admit_step. The CLI tests reached K four
times and reproduced the same fixture failure. Rung 3 remains open.

Seven alternating process pairs on the same Mach-O workload gave median
K 9,768,958 ns and Rust 2,948,375 ns over 500,000 calls. Median maximum
resident set sizes were 6,078,464 and 6,062,080 bytes respectively.
The median Rust control took 3,346,875 ns. Other jobs were running.
These observations describe a loaded machine and do not isolate a
compiler effect.

A fresh six-per-file sweep changed four of the sampled path predicates.
All four were refused. The same five equivalences across both groups
remain in mutation-survivors.tsv. Adding the directory identity job
raised the native path comparisons to 1,024. New mutation checks exercise
the exact replacement message and each of three short lookup loans.
The final sample after this change rejects 88 of 90 storage edits.

## Windows write model

The extracted private Windows write_files loop is driven by a model of
directory handles and files. The byte tape contains every attempted
effect, including drop, the handle, the exact argument and the modeled
reply. K replays 28 such traces. These include empty input, nested and
empty components, partial writes, interruption, zero progress, existing
children and failed private creation. Ten additional cancellation cuts
check that no acquired handle survives. The fixture does not model
an NT volume, ACL inheritance or junction traversal. Real NT operations
and the Windows test suite still need a Windows host and exact-filesystem
support. The six sampled write-job mutations were refused. Storage now
has 96 sampled edits, including the two equivalents already documented.

## Transport wire and response checks

The first transport graph imports trust_origin.lsrk from the unmodified
trust port. It uses base radix operations and retains its own lowercase
check, since the shared hex decoder also accepts capitals. The status
and body job distinguishes an optional absence from all other non-200
responses. It scans each Content-Length once and checks a decimal
overflow before multiplication. The header bound is checked before any
read. A conflicting later length takes precedence over that later
length's size. A single extra byte detects oversized bodies.

The first independent run passed 155 fixed cases, one private suite
and seven million generated comparisons. The generated work includes
two hex widths. There were 167 Lean approvals and 106 residual checks.
26 targeted edits failed the comparison. The first sample exposed
missing tests for an undersized name buffer, a second build delimiter
and TLS message selection. All twelve sampled edits were refused on
the rerun. See transport/README.md for the oracle boundary.

The first transport overlay passed all 96 original toolchain tests with
54,324 completed calls to 44 of 45 required symbols. The sole missing
entry was still xtc_admit_step. The fetch test passed with five URL
calls, six name calls, six validations and 25 HTTP steps, covering the
single case in fetch_tests.rs. The negative-control executable caught
all 45 early returns individually and the all-omitted case.

## Bounded release objects

Forty-two additional native comparisons and fixed replays exercise
file sizes 0, 1, 8, 65,536, 65,537 and 131,073. The K job checks
exact-size mismatch before the upper bound, skips work-count tracing
for signing keys and rechecks held metadata only after a full read.
The private suite injects early EOF, a changed file, an interrupted
read, stale tickets, errors, cancellation and closing with an existing
refusal. A sampled close cancellation survived until the suite canceled
that request explicitly on both the success and failure paths.
All 18 transport samples and 35 targeted edits now fail checks.

## Signed release heads

The first combined transport run with the bounded reader passed 96
toolchain tests. The runtime audit saw 54,923 calls to 45 of 47
symbols. It missed xtc_admit_step and xtc_release_read_reason. The
independent release reader comparison exercises the latter on size
refusals. The CLI failed the same fixture with 166 passes and four
calls to one symbol.

K now decodes the deny-unknown-fields object and seven-element
sequence forms, checks unsigned integers and lower-case hex, creates
the canonical bytes and calls trust_ed25519. The existing trust
verifier and SHA-512 implementation share a module to access private
field operations. Host target lookup uses the same API policy module
as payload. A signed but unsupported target can fail only after the
signature check. The adapter maps the resulting tag to the Rust
refusal or reconstructs the seven fields from unpublished spans.

Eight accepted heads and 36 refusals matched the stock verifier with
deterministic Ed25519 fixtures. The million generated head comparisons
periodically include signed inputs and otherwise vary the JSON and
field contents around a record with a missing signature value. Total
transport replay is now 241 plus the private suite. Lean approved
2,074 sites and retained 1,105. All 46 targeted mutations and 23 of
24 sampled changes failed. The equivalent guard is in mutation-survivors.tsv.

## Commit records

The release parser uses 12 slots keyed by the vendored API's component
ordinals. All duplicate part values must deserialize. Hash and length
validation uses the last value kept for each name. Optional tree and
version spans preserve empty versus absent. The core archive's serde
flatten attribute makes the top-level extra fields stricter than the
ignored fields of a part. One fixed case with false in an extra array
exposed a missing event code even after the first million generated
records passed. The decoder now accepts that event and rejects malformed
strings where flatten requires a value.

All 77 new comparisons (33 acceptances) including every allowed part
matched the linked Rust parser, with 318 fixed cases in all and nine
million generated. K and Wasm compare every span and pin. Lean approved
2,180 sites and left 1,188 checked. All 62 targeted changes failed.
The sample reached 28 of 30 refusals. Changing the impossible error
return after unquoting a validated key is the second equivalent.
The Rust adapter still constructs the public BTreeMap and dispatches
archive validation and extraction.

## Fetch deadlines

K requests a clock sample before spawn, another before waiting and
a final one before releasing the result. Returning a worker error
still requires the last check. A failed HTTP operation already owns
the error and bypasses the final clock check. A successful optional
miss checks the clock but emits no observation. The Rust driver holds
the channel, closure and opaque Instant. The worker can finish after
timeout with no caller left to publish its result.

Extracted fetch methods with scripted host effects matched 37 traces.
All 355 transport inputs passed optimized, sanitizer, Pilot and Wasm.
The six sampled deadline changes were refused. The real loopback case
now logs 35 deadline steps in addition to its prior 42 calls. With
the record parser and deadline driver installed, all 96 toolchain
tests passed, with 55,973 calls to 48 of 50 required symbols and
215 calls to the new parser. The same two symbols were unreached.
The compiled negative control caught all 50 individual omissions
and the all-skipped case.

Across the full transport suite Lean approved 2,211 sites and retained
1,188. Nine million generated comparisons passed and all 70 targeted
mutations were refused. The CLI returned the same fixture failure
with 166 passes. All checked calls came from the actual bindings.

## Staging and directory durability

The K job keeps a temporary file private until the final sync. Tests
cover short and interrupted writes, a zero write, cancellation, stale
or repeated completions and cleanup after permission and sync failures.
The live Unix oracle checks five lengths and modes, two missing parents
and successful and failed directory sync. The temporary filename
operation is still supplied by tempfile. Its errors include independently
random names. The first exact text comparison failed on those six
characters. Both suffixes now have to match the six-character alphanumeric
grammar. Everything else, including the full path prefix, must match.

A sampled edit accepting a repeated completion led to an additional
terminal-state test. All six sampled edits to stage.lsrk then failed.
The 364 fixed replays, private suite and nine million generated cases
passed. The gate refused 79 targeted changes. Lean approved 2,246 sites
and retained 1,191.

## Verified archives

K orders the fetch, unpack and accept effects and compares the full
core manifest to every recorded part. The driver lends borrowed views
of the published record and the extracted manifest. It retains bytes
and unpacked files until transfer or failure. The archive group's
unpack operation is still Rust. Until its parts_for interface arrives,
xtc_release_wants in transport/archives.lsrk is a local stand-in for
toolchain/src/parts.rs. It uses the existing API ordinals.

The 25 scripted comparisons extract verify_selected_archives and
check_manifest from the pin. They compare callback order and every
error field. They exercise all seven use modes, all 11 part names and
a core-only record. A mutation issued an extra pin request beyond the
last entry. The first simulated response accepted it. The replay now
checks each requested index before responding and counts all checks
before publication. All six sampled changes to archives.lsrk failed
on the rerun. The 389 fixed comparisons and 95 targeted edits passed
their gates. Lean approved 2,291 sites and retained 1,198.

## Origin routing

The Rust fixture methods supplied 36 local and remote requests and
12 development CA lookups. The adapters check lookup order as well
as the result. A present empty setting suppresses the compatibility
fallback. For archive downloads K chooses either the exact recorded
size or the 512 MiB ceiling. The result distinguishes a failure to
obtain bytes from a mismatched length. All 437 fixed cases replayed
on native optimized, sanitizer, Pilot and Wasm. A sampled edit dropped
the request ticket check. Each case now injects a stale completion
before the real one. The replay rejected all six sampled routing
changes on the rerun.

With the original unpacker, the linked tests made 17 archive steps,
3,885 staging calls, 234 route calls and 60,429 K calls in total.
They passed all 96 cases and reached 53 of 55 entries. The audit gaps
are still xtc_admit_step and xtc_release_read_reason. The loopback
test alone made 92 calls, including 10 to choose and finish its five
requests and five CA decisions. The compiled negative controls detected
all 55 single omissions and one complete omission.

With routing linked, Lean approved 2,323 sites and left 1,198
checks in the transport library. Nine million generated inputs
matched and the 107 targeted edits all failed. Of the 54 sampled
changes, 52 failed. The two equivalent edits are in
mutation-survivors.tsv. The original CLI still reports the single
push.evolution-refused fixture failure with 166 passes.

## HTTP client errors

K maps library and nested I/O variants to the caller's exact refusal,
including the Linux advice for an empty trust store. The adapter
borrows the unclassified library display text. The oracle supplies
18 concrete ureq errors and 44 configuration cases. The Linux cases
simulate the platform selector and environment reads on macOS. They
compare the original lookup and remedy code, including empty search
path components, without accessing the machine's certificate store.
The first sweep found a missed Protocol branch. A real
BodyContentAfterFinish value from the pinned ureq-proto closes it.

All 499 fixed comparisons and one private suite passed on the three
K builds and Wasm. All 116 targeted edits and 58 of 60 sampled edits
failed, with the two previously documented equivalents. Lean approved
2,349 sites and left 1,199 runtime checks in the transport library.
The preceding joined routing check at 8232e1d00 observed 60,417 calls
and the same 53 of 55 entries as the earlier isolated integration.
Retry counts vary with scheduling. The same CLI fixture still failed.

## CA bundle decoder

The parser's observable result includes the order of certificates,
their original DER bytes and the first malformed recognized section.
The K decoder validates other recognized section labels without
publishing their bytes. The eight-symbol batch boundary matters.
For instance, an invalid ninth character takes precedence over a pad
in the first batch. The differential oracle uses the pinned rustls
PEM iterator. No real private material or host store is an input.

The 69 fixed cases include 33 successes, multiple certificates,
non-UTF-8 markers, carriage returns and missing terminators. Of a
million generated inputs, both implementations accepted 76,180
and refused 923,820. The expanded suite passed 568 fixed tests, one
private suite and all 132 targeted edits. All six new samples failed.
Lean approved 2,397 sites and retained 1,261 checks. This evidence
covers the PEM representation. X.509 and the TLS stack stay external.

## CA file reads

K asks for a nonblocking open, then at most 64 KiB per read. Only
WouldBlock samples the clock and orders a sleep of at most 5 ms.
Interruption retries at the same offset. After a successful open K
orders close even on cancellation. The oracle substitutes the host
file and clock around Rust's own read_to_end loop. It coalesces
consecutive byte counts between observable events so the comparison
does not depend on the standard library's Vec growth strategy.

All 41 new cases matched, including 4 MiB plus one byte, partial
reads followed by interruptions, a late clock and sub-millisecond
waits. The 609 fixed comparisons and private suite passed across
the three K builds and Wasm. The targeted runner now compiles in up
to two independent scratch directories and records both the seed
index and failed assertion. All 146 targeted changes failed. Of 72
sampled changes, 70 failed and the two known equivalents survived.
Ten million generated comparisons still match. Lean approved 2,445
sites and retained 1,267 in this version of transport.

With CA reads and the HTTP error mapper linked, all 96 original
toolchain tests passed. The trace saw 60,511 completed K calls and
58 of 60 required entries. It included 82 calls to xtc_bundle_step
and one each to xtc_bundle_reason, xtc_pem_certificates, xtc_pem_error
and xtc_http_error. The original FIFO deadline test passed. Only
xtc_admit_step and xtc_release_read_reason remained unreached.
The controls detected all 60 single omissions and a complete skip.
The linked build approved 4,003 sites and retained 1,867. The CLI
passed 166 tests and failed its same diagnostic fixture.

## TLS root selection

The 72 new cases cover both platform configurations and both URL
schemes. An explicit path wins even if it is empty. On macOS, HTTPS
still reads SSL_CERT_FILE first. A late read receives the selected
variable's repair hint. An unrelated failure keeps the reader's own
diagnostic. The reference extracts the pinned builder and records
its environment and read operations, including the label and remedy.

Three of six sampled changes survived by dropping parts of the
output argument guard. New private tests reject invalid variable
selectors, result tags and undersized length slices. All six changes
failed on the rerun. The 681 fixed tests and private suite passed
across the three K builds and Wasm. All 157 targeted changes and 76
of 78 sampled changes failed. The same two equivalent edits remain.
Lean approved 2,482 sites and retained 1,272 in transport.

## Public key, epoch and work counters

The presence of a compiled pin suppresses the debug environment
lookup even if the pin cannot decode. The oracle tests that distinction
with synthetic public values, measuring both lookup count and result.
It also passes real SystemTime offsets on each side of the Unix epoch,
including one nanosecond before it. The work counter cases check the
operation, object kind and byte count through the largest host usize.

All 793 fixed comparisons and a private suite passed on the three
builds and Wasm. The 170 targeted edits failed, as did all six new
samples. Across the 84 samples, only the two documented equivalents
survived. Lean approved 2,492 sites and kept 1,272 in transport.

To keep the full check practical, each of the earlier 157 changes must
now fail on its observed input from the full Wasm replay at 964854725.
The check maps a digest of the change to a committed input digest or
the private suite. It requires that exact assertion and rejects an
absent input, compilation error or trap. All 157 still failed at their
expected assertions. New changes run the full Wasm suite until an
assertion fails. Every baseline and independent kmutate sample still
uses every input.

## HTTP attempt ordering

All 30 scripted attempts matched the pinned GET methods. The agent
fixture records the four timeout selections, disabled proxy lookup,
redirect limit and both implicit error switches. It compares early
returns at each effect, clock overflow and the distinct required
and optional responses to a miss. The implementation asks the host
to do a single GET. HTTP and TLS libraries remain host code.

All 823 fixed tests and a private suite passed on three builds and
Wasm. The 178 targeted edits failed, including the 157 pinned inputs,
as did 88 of 90 sampled edits. The two documented equivalents remain.
Ten million generated cases matched. Lean approved 2,513 sites and
retained 1,273 checks in transport.

The HTTP overlay completed 61,488 K calls in 96 passing tests.
The loopback fixture alone reached 142 calls, including 35 attempt
steps and five root selections. The audit saw 63 of 66 bindings.
It missed xtc_roots_text, xtc_release_read_reason and xtc_admit_step.
The controls caught each of the 66 single omissions and a full bypass.
The CLI made five calls across two entries. It passed 166 tests and
failed the same diagnostic fixture. The linked build approved 4,071
sites and retained 1,873. The full command exited 1.

## Origin checkpoint codec

At 49a000de2 there was no signing directory. Commit d32b46485
took the group before implementation. The codec borrows the original
signed bytes. It validates the 64 KiB cap before UTF-8, checks the
first separator, preserves the exact field order, distinguishes two
hex digit errors in the same pair, and limits the signature list
before decoding it. It uses the shared XtcCheckpoint layout and
base's text, number and radix modules. The adapter converts views
into the types owned by the Rust caller. The pinned signer creates
one genuine test envelope with deterministic synthetic keys.

Of 202 fixed parses, 28 succeeded and 174 refused. Fourteen format
cases and the private suite also passed with three arms and Wasm.
The native comparison matched a million formatted payloads and
a million parses, including 295,583 successes and 704,417 refusals.
A change allowing A in one position survived when both digits
were uppercase. Twelve cases isolate the first and last uppercase
digits in each position across the three digest fields. All 30
targeted edits and six sampled edits then failed. Lean approved
307 sites and left 269 checked in this group. A fixed upper bound
and an early exit resolved a cutpoint failure in the replay loop.
The cap fixture needs a larger test stack on Wasm.

The joined release build approved 4,148 sites and retained 1,949.
This slice covers serialization and parsing only. Rust still decides
whether any key, group of signatures or supplied floor is trusted.

The four-group checkpoint run passed all 96 unmodified toolchain tests
with 62,077 completed K calls. All three checkpoint bindings ran. The
audit saw 66 of 69 required bindings and detected each single omission
and a complete bypass. It still missed xtc_admit_step,
xtc_release_read_reason and xtc_roots_text. The CLI exercised five calls
in two bindings, passed 166 tests and failed the pinned diagnostic
fixture. The full run returned 1. It started before the archive claim
at bb7a9e77e. Its combined ledger reflects the map at its start.

## Checkpoint authentication

The standalone reference includes four private Rust bodies extracted
from the pinned crate. It verifies the exact public parser result
against the root domain, channel, version, digest, freshness policy
and ordered targets keys. The adapter marshals labels and public keys.
K owns the comparisons and failure order. The unchanged trust queue
suppresses repeated pairs, keeps the first matching key and interleaves
the queues. Its empty answers slice selects the K Ed25519 verifier.
This is experimental verification of public inputs only. Signing still
uses Rust. A root accepted here can still fail the later floor checks.

The 277 fixed cases include 19 threshold and 42 authenticated
checkpoint comparisons. Twelve of those checkpoints passed and 30
were refused. The three native arms and Wasm passed, including the
private suite. Six multi-signature cases first exceeded five million
Pilot steps. With the compiler's updated 50 million step option, all
278 tests passed. The three million generated comparisons include
a million role checks. One thousand accepted a valid signature,
one thousand changed a signature and one thousand raised the required
threshold. The rest varied unknown IDs. This distribution stresses
dispatch more than elliptic curve arithmetic.

The first six samples of the private UTF-8 bridge survived. Adding
private range probes and a split SHA-256 comparison caught the new
sample. All 18 sampled changes failed on the three files. Two targeted
edits to the signature framing first trapped on malformed or short
data. The Wasm dispatcher now begins with a valid long role before
checking malformed loans. Both edits produced a wrong answer on
that input. The targeted check requires an assertion, never a trap.
All 52 targeted changes failed. For 31 it also checks the precise
observed input by digest or the private test. The signing build approved
1,000 sites and retained 660. The joint build approved 4,490 and
retained 2,196 after resolving duplicate native digest and URL exports.

An experimental second overlay sharing Cargo outputs with the first
ran the old test binary. The audit missed both new bindings, and the
binary's dependency file still named the earlier workspace. Discard
that result. In a fresh target directory all 96 toolchain tests passed
with 64,904 K calls. The two bindings ran 1,576 and 827 times. The
audit saw 68 of 71, missing the same admission and two error paths.
It caught all 71 single omissions and a complete bypass. The new
adapter additionally tags completed calls with a digest of the native
archive and overlay sources and rejects a stale log. The independent
test of the tag rejected missing, wrong and unknown entries.

## Archive policy and part selection

Archive was open at 74a884c05. It tied with client and origin at
two direct dependents. I took it in bb7a9e77e before implementation.
The membership predicate is now shared with transport. All 178 edits
from the isolated transport gate still have a unique site, including
the five membership decisions. The earlier stand-in is gone.

The fixed archive transcript has 389 comparisons. They cover seven
uses, 50 cache directory observations, 108 component entries, 32
relative names, 54 hex cases, 72 mode selections, 13 digests and 53
archive limits. All passed across three K builds and Wasm, along
with a private test. The limits included 24 successes, 16 failures
before gzip and 13 after it. The adapter kept the original gzip
algorithm. The K replay verified its position and both byte lengths.
Compression, decompression, tar and the full manifest path remain
open. The file mode fixture originally left a file without write
permission between two invocations. The oracle now opens a new
scratch file and unlinks it immediately, keeping the handle alive.

The four generators matched a million inputs each for safe names,
lowercase hex, mode selection and SHA-256. All 44 targeted edits and
18 sampled edits failed. Lean approved 1,631 sites and retained 751.
The full static build approved 4,578 and retained 2,254. A separate
toolchain run passed 96 tests with 70,448 K calls. The eight new
bindings all ran, including 79 archive size decisions and 27 ordered
part selections. The audit detected all 79 individual omissions, a
complete bypass and a stale artifact. It reached 76 of 79 entries.
It still missed xtc_admit_step, xtc_release_read_reason and
xtc_roots_text and returned a failure.

All nine payload tests ran through K. The original archive-limit
test alone recorded seven calls with its own thread name. Its first
accepted tar and two tiny inputs each reached both size checks. The
oversized tar stopped immediately. The aggregate audit still requires
the earlier eight cases and now requires this exact trace count too.

### Combined check through 4e87217e2

At 16:51 UTC origin/port/exact3 was unchanged at 74a884c05, with no
other toolchain group or request. The four-group check on the signing
changes passed all 96 Unix toolchain tests and logged 63,705 completed
calls over 68 of 71 bindings. Its CLI passed 166 and failed one with
five K calls. The five-group run then passed all the isolated checks
and all 96 original toolchain tests. It reached 76 of 79 bindings in
69,224 calls. Calls vary between runs, including the polling loops.
The CLI reached six entries in 23 calls. It passed 166 and failed
every_cli_id_is_produced_by_its_fixture at cli/tests/fixtures.rs:237.
The same three missing bindings keep the independent audit red. The
stale artifact, full bypass and all 79 single omissions were detected.

The repository check passed 22 regression cases and 1,978 references
in 299 documents with no unchecked references.

### Windows names and decoded manifests

K now selects the host and component errors, Windows path check,
required entry, bake library, version, commit and optional part pins.
Rust still decodes the JSON. The filename pass preserves two distinct
error orders. A malformed name or a collision wins in map order. Only
if that pass succeeds can a prefix conflict win, in uppercase byte
order. This uses the vendored grants component validator and the
unchanged text and map modules from base 006. Building the isolated
archive now also brings in payload, so the target failure formatter
is the same as in the joined graph.

A generated short key exposed a bounds trap in the initial BIN/EXACT-
comparison. The implementation now checks the prefix length before
comparing bytes. The replay helper initially failed Lean at a quotient
used as a range end. Naming the bound restored the full Wasm replay.
The 114 filename and 387 manifest cases bring the archive total to
890, with one private suite and six million generated comparisons.
All three builds and Wasm matched. The 83 targeted changes failed by
wrong result. The first 60 are tied to specific input hashes or the
private assertion. All 30 sampled edits were refused. Lean approved
2,506 sites and retained 1,140 in this group. A native joined build
approved 4,943 and retained 2,409.

An independent Unix overlay passed 96 original tests with 70,514
calls over 79 of 82 entries. It recorded 154 target checks, 125
structure checks and 33 Windows table validations. All 82 omission
controls, the full bypass and the stale executable probe were caught.
The audit still exited with the same three required paths uncalled.
There was no native Windows system call comparison.

### Optional parts, bootstrap and application pins

K checks usage, order, all requested pins and core identity before
any part installation. It selects the app and airgap mode, orders
calls under a shared deadline and checks the installed component,
commit and marker size. A failure can leave earlier cache entries.
The returned collection remains private on failure. The original
install_parts algorithm and the K driver see the same scripted
installer observations. A separate comparison calls the unmodified
export directly for preflight. The 135 traces include 50 pairs of
transfer logs. Both sides matched on name and byte count. The first
harvest included variable timings in the vector stream. The harness
now checks each timing field separately and keeps only deterministic
data in the vectors.

The bootstrap selector checks every argument before checking the host.
It accepts the leading or trailing pack verification flag and returns
both release operand indices. Invalid update flags remain deferred
until after origin and app checks. The 157 selector inputs compare
against the selection blocks from the pinned command with external
operations removed. All command effects remain in the integrated
run. The pin selector compares decoded application fields and writes
the hash or complete reason. A sampled guard change survived when an
unrelated end check also rejected the case. A malformed key end with
a matching final offset now isolates that guard.

On 9d7587d8, installation passed 1,025 fixed replays and 106 targeted
edits. The subsequent bootstrap and pin checks matched 1,249 fixed
replays and nine million generated inputs, with 96 passing crate tests
and 70,618 calls over 82 of 85 entries. The latter run reached the
bootstrap 22 times, the installer 82 and the pin selector 27. The new
compiler arrived before completion of the remaining mutation runs.

### Compiler and checker deployment

The toolchain changed during the combined gate. On the first attempt
signing mutation 13 and the separate bootstrap mutation 75 failed
to build the unchanged base number module. At 17:17 UTC the coordinated
branch reached 0b618a2e6. The new compiler 91ed8193 and the previous
checker rejected the constant remainder examples in BLOCKERS.md.
After a fresh merge, all four standalone groups and the joined check
failed Lean. These failures do not count as mutation refusals. The
checker changed at 17:20 UTC. Both reductions and the complete base
number module passed again. The scratch workaround was discarded.
Rerunning on the matched pair is required for current evidence.

### Matched compiler and checker, 91ed8193

The complete archive comparison at 07b5cb143 passed on the matched
pair. The group verified 2,649 sites with Lean and retained 1,182
checks. All 1,249 fixed cases and the private suite passed in three
builds and Wasm. Nine generators compared a million inputs apiece.
The 140 targeted mutations failed by wrong answer. The first 106
also checked the digest of the failing observation or the private
test. All 48 sampled edits were refused after isolating the pin
key-end guard. The native run checked 50 paired transfer logs.
The observations, assembled module hashes and test driver sources
matched the archive submitted to the scheduled combined check.
The repository checks passed 22 regression cases and 2,028 LLP
references in 299 documents.

### Current timing baseline

Seven alternating 500,000-call process pairs on 91ed8193 with the
250bd08bb sources gave a median of 6,579,375 ns in K, 2,937,833 ns
in Rust and 2,932,750 ns in the Rust repeat. Median peak RSS was
6,062,080 bytes for K and 6,045,696 for both Rust runs. The arm64
Mach-O device acceptance path includes the K binding call. K took
about 2.24 times as long here. These are shared-machine observations
on a single input. They do not time the archive codecs or installations.
See oracle/bench-91ed8193.txt for each pair. The corresponding joined
build approved 5,091 sites and retained 2,446.

### Combined gate on the matched 91ed8193 tools

The rerun at 29909800f verified the imported records, their 145
fields and their by-value calls in the two consumers. All four
standalone checks passed. The combined build approved 5,091 sites
and kept 2,446 checks. Across the five groups the replay covered
3,192 fixed comparisons, 40 million generated comparisons and 469
targeted mutations. The crate passed 96 tests with 69,344 completed
K calls across 82 of 85 required functions. The audit rejected each
of the 85 omitted bindings, a completely bypassed library and a stale
artifact. It still reported xtc_admit_step, xtc_release_read_reason
and xtc_roots_text absent from the original crate tests.

The CLI reached seven functions over 25 calls, including three
installation steps. It passed 166 tests and failed the same diagnostic
at cli/tests/fixtures.rs:237. The overall result is failure. The
earlier checker outage did not recur.

### Extraction and member verification

The decoder still uses Rust for gzip, reading individual tar fields
and decoding JSON. A nine-word K job checks the compressed hash
before requesting decompression, bounds the result, checks the final
two blocks, evaluates names, types, modes and counts, requires one
manifest and checks every listed SHA-256, size and executable bit.
It aborts on the first mismatch or child failure. The Rust adapter
retains the map and the reader until K releases them.

The isolated oracle compared the exact output bytes, modes and errors
for 55 additional compressed fixtures using the pinned archive helper.
Seven succeeded and 48 returned refusals. The native boundary cases
have 4,095, 4,096 and 4,097 entries. All 1,304 vectors and the private
suite passed in three builds and Wasm, alongside nine million generated
comparisons for the earlier functions. Lean approved 2,729 sites and
retained 1,194. All 170 targeted edits were refused. The first sample
missed cancellation after an invalid operation. Adding cancel after
finish and after operation 10 brought the sample to 54 of 54.
The standalone integration passed 96 tests with 71,388 calls to 83
of 86 entries. Extraction accounted for 1,172 calls. The same three
entries were missing. The aggregate evidence covers the preceding
combined build until the next full check finishes.

### UStar bytes and the original target tests

K now writes the entire tar stream. The compressed representation
still comes from Rust. One generated path first disagreed with the
pinned tar writer at header bytes 98 and 99 and in the checksum.
The path begins with 24 copies of 猫, then a directory of 25 emoji
and a file of 35 beta characters. A failed UStar attempt already
copied a component. UTF-8 truncation in the GNU fallback replaced
only a shorter name and its terminator. The K writer now preserves
those remaining bytes in the header. That path and a truncation
that creates a parent component are explicit regression cases.

The isolated graph approved 2,766 sites and retained 1,233 checks.
All 1,424 fixed vectors, the private suite and ten million generated
comparisons passed. These include 120 new fixed comparisons and one
million generated tar outputs. All 195 targeted edits failed at an
assertion. The first 170 also matched their pinned observation.
The sample refused 59 edits. Changing the guard from at least 2
to greater than 2 is equivalent because the UTF-8 boundary lies at
or after byte 97. See archive/mutation-survivors.tsv.

The joined Unix library approved 5,208 sites and kept 2,497 checks.
The original toolchain tests passed 96 of 96, calling 84 of the 87
required functions 71,647 times. There were 254 tar calls, 1,172
unpack steps and 22 bootstrap calls. The three earlier omissions
remain. Each target test and each archive test then ran in its own
process with an empty call log. The counts in archive/oracle/case-replay.json
are separate from the main run. All eight target tests reached K,
including the Linux hash comparison and multiple dynamic headers.
The archive suite passed all 31 tests. Thirty reached K. The hourly
retention test runs pack_test.py and never enters the Rust crate.
It remains visible as an uncovered case. The Unix lookup helper
supplied the PATH fixture. Windows staging remains untested.

### Reproducing the manifest bytes

The K writer now owns declaration order, field names, escaping,
component names, numbers and both maps' output bytes. It consumes
the ordered views of the original BTreeMaps. Rust retains physical
storage and input JSON decoding. One input exposed an error in the
harness. Python's string splitlines broke a valid JSON string at
a Unicode separator. Splitting the UTF-8 bytes before decoding
preserves the actual records. The failing replay on Wasm was a
Lean cutpoint failure in the two loops that reconstruct u64 rows.
Checking local counts against the fixed arrays resolved it. The
reduced example is in the lane's BLOCKERS.md.

All 94 new fixed serializations and a million generated manifests
matched the original typed serde_json output. The archive total is
1,518 fixed vectors plus the private suite, eleven million generated
comparisons and 219 targeted refusals. The matched 91ed8193 build
approved 3,035 sites and kept 1,435 checks. Each targeted failure
matched its pinned observation. Of 66 samples, 64 were refused.
The component writer's only outputs for ordinals 0 to 11 have four
to thirteen bytes. Replacing the disjunction between the zero and
oversize checks with a conjunction cannot change the outcome.
The other equivalent edit is in the tar UTF-8 boundary.

The joined overlay approved 5,240 sites and retained 2,526 checks.
It passed the 96 crate tests and recorded 71,724 calls, including 72
serializations and 254 tar calls, over 85 of 88 required functions.
The original targets suite reached K in all eight cases. The archive
suite reached K in 30 of 31 cases. The Linux archive hash remained
unchanged. The stock CLI mismatch and the same three audit gaps are
unresolved. The separate combined rerun of the earlier sources at
17:59 UTC again passed 96 crate tests and failed the CLI fixture.

### Origin stage and sequence handling

The first origin group comparison covers ordered stage preparation,
versioned witness names and sequence and time floors. The two merge
operations differ when a timestamp digest is absent, an equal
sequence acquires a digest, or a nonzero sequence has no current
value. At equal sequence two different digests leave the previous
value unchanged and produce a conflict message. A missing trust
directory and a live floor have different zero-sequence behavior.

The stage oracle injects failure into each of seven operations and
also tests success for all eight combinations of initial conditions.
It calls the original method with recording file objects and compares
each request, retained descriptor and stage names, and the first
failure. It makes no assertion about real power loss. K owns the
operation order, resource mask and terminal status. The Rust adapter
retains descriptors and paths, performs the actual I/O and still
owns operations after staging.

On 91ed8193 the standalone gate approved 202 sites with 150 residual
checks. All 682 observations and the private suite passed in three
builds and Wasm. The generators ran one million comparisons apiece
for targets, timestamps, the clock calculation, names and staging.
A sample missed malformed buffer sizes. After adding isolated
short and oversized inputs the sample refused 17 of 18 edits. At
equal times writing the same u64 twice makes no observable change.
Targeted edit 16 initially caused a bounds trap. Testing a too-large
result array before a too-small one made the wrong decision visible
without trapping. The new run refused all 48 edits by assertion.

The joined build approved 5,297 sites and kept 2,536 checks. All
96 crate tests passed with 76,906 calls to 89 of 92 bindings, with
the same three uncalled entries. There were 1,906 stage calls, 853
merges, 2,387 marker names and 36 time calculations. Replaying the
two origin unit cases separately made 17,445 calls, including 1,366
stage calls in the interruption matrix. Eight separate recovery
runs made 4,312 calls. Neither count is added to the main suite.
Post-exposure recovery remains in Rust. Rotation can now exercise
the partial staging and floor paths.

### Trust directory scans

K now selects directory operations, counts entries before decoding
the iterator result, sorts canonical versions and probes for metadata
with or without temporary stages. The two root predicates differ.
The presence test accepts a positive number with a leading plus or
zeroes. Listing a version requires its canonical decimal spelling.
Invalid UTF-8 still consumes an entry. Cleanup records indices at
opposite ends of a bounded array so both phases keep enumeration
order. It drops the iterator before unlinking. The first sync must
succeed before K requests removal of an older checkpoint. A missing
file during unlink is harmless. Rust retains names and performs
each requested host action.

The native scan oracle compared the pinned Rust methods with ordered
fake directory observations, including the name on each unlink.
Sixteen larger comparisons cover the two caps and a read error at
entry 8,193. In that case the cap takes precedence. The 367 new
fixed cases and one million generated scans bring origin to 1,049
cases plus its private suite and six million generated comparisons.
All three builds and Wasm passed. Lean approved 390 sites and kept
285 checks. All 84 targeted edits and 23 of 24 samples were refused.
The equivalent time comparison remains documented.

The linked build approved 5,423 sites and kept 2,629 checks. All 96
crate tests passed with 85,447 calls over 90 of 93 required entries,
including 8,807 scan steps. The same three omissions remain. Separate
runs reached K scans in each recovery case and both origin unit
tests. They made 5,314 and 22,654 calls respectively. Actual power
failure, post-exposure recovery decisions and drop handling remain
outside the coverage of this scan.

### Six groups on 91ed8193

The 18:45 UTC run passed all six differential checks. The joined
library reported 5,423 approved obligations and 2,629 residuals.
All 96 stock toolchain cases passed, with 84,133 calls across 90 of
93 required entries. The same three external calls were absent.
All 93 individual omissions and the two global controls were detected.
The CLI made 25 calls across seven functions and passed 166 tests.
The same push.evolution-refused fixture failed at fixtures.rs:237.
The archive retention test still exercised Python alone. The gate
returned 1. combined.json ties this run to the six groups, their
sources, and the failed joined evidence.

### Update receipts, cache rollback and app exchange

The loader, updater and cache guard still live in the scratch Rust
workspace. The overlay replaces the status text, saved-receipt
comparison, clock and pin checks, five-field trust comparison, trust
state codec, cache confirmation and drain, and exchange finish and
restore. See client/README.md for the lifetimes of the byte buffers,
operation state, errors and displaced file. The original updater
still controls the outer transaction, locks, downloads and activation.

The native differential harness compiled the original private
SavedReceipt, the age calculation and stored-state codec directly
from the pin. It called the public Rust renderer and head comparator.
The cache and exchange trials supplied file observations to extracted
Rust methods. The 868 fixed cases include 191 saved receipts, 64 pin
and age decisions, 145 summaries, 39 head pin checks, 148 cache traces,
38 trust encodes, 171 trust decodes and 72 distinct exchange traces.
The latter exhaust four initial identity classes and all 17-bit
failure masks in the model, folding identical observations. Compare
the full operation order, which error is returned and whether the
commit guard ran. A late checkpoint error can take precedence over
a failed sync. A later rewrite can require keeping both files.

On 91ed8193 the client gate passed three-arm and optimized Wasm replay,
one private suite, eight million generated comparisons, 168 targeted
assertion failures and 36 of 36 sampled refusals. The first sampled
writer pass missed inconsistent history and offset loans. Direct
invalid-loan tests caught both edits on the rerun. Targeted seed 120
initially trapped when a mutant accepted eight words. Checking the
nine-word initialization before the short input exposed a wrong return
instead. The initial witness for seed 122 never supplied status 3.
The harvested unreadable-stage trace does. The final run accepted
only a failing numbered assertion for every edit.

The separate Unix overlay including client passed 96 of 96 and made
85,488 calls across 93 of 102 required bindings. All 102 omission
controls and both global controls failed as expected. The six HTTP
and confined-path tests made 3,086 calls and the two trust-path tests
made 34 calls in separate runs. Their individual symbol maps live in
client/oracle/case-replay.json. Five client entries were covered by
the differential program alone. Updating the trust loader also moved
the last release hex decode inside K. The adapter audit still lists
the unused external decoder along with the three earlier misses.

### Withdrawal, expiration and read-only anchors

The K scan walks commits in reverse. At each match it marks the
intervening rows back to the nearest prior equal commit. A range
already covered by a later pair can be omitted because that later
pair ends after the current row. The pinned comparison includes
all strings of lengths zero through five on a three-name alphabet,
nested and overlapping pairs, empty names, UTF-8 names and a run of
65 equal commits. It compares flags with the extracted Rust loops.
Input order, byte offsets and flags are distinct loans. The host
still supplies rows and record lookup. Worst-case lookup time remains
quadratic. The catalog summary truncates hashes at Unicode scalar
boundaries. The anchors read enrolled app state without changing
its floors. The file path gives a fresh state after the host returns
a verified root. Page encoding, history traversal, threshold checks
and publication still run in Rust.

The 659 observations include 367 withdrawal cases, 147 time windows,
70 anchor transcripts, 48 summaries, 18 decimal cases and nine digests.
The clock oracle initially let edit 21 survive because an absent
time always carried zero. The private replay now supplies an ignored
nonzero time with clock checking disabled. Six million generated
comparisons and all 66 targeted edits passed. Sixteen of eighteen
samples were refused. The two equality edits in rows.lsrk cannot
change the endpoint or make zero exceed 300. See the survivor ledger.

The direct toolchain overlay passed all 96 tests and reached 100 of
109 required symbols in 87,800 calls. The nine external misses are
unchanged from client. The audit rejected 109 single omissions,
one complete skip and a stale executable. All ten catalog unit tests
and the enrolled anchor case used catalog K functions. The latter
made 16 calls to xtc_catalog_anchor. The direct per-case results
are in catalog/oracle/case-replay.json.

## Rotating keys and crash recovery

Both original test files were byte identical in the scratch workspace.
The four R38 cases made 2,404 K calls in isolation. The three crash
cases made 4,637. All seven reached both the origin marker and scan
operations. Original Cargo, joined Cargo and the individual replays
all passed. The call totals include other linked K operations. They
do not imply that K performs the entire recovery protocol.

The trace captured 311 marker inputs and 122 sequence merges. The
original tests generate fresh keys, so the harness verifies the saved
433 inputs and captures 433 new ones, retaining case identity and
comparing each answer with the pinned Rust function. The initial
fourth edit survived. No live merge presented an older sequence.
Two observed floors now supply six controls for rollback, equal
retries and a one-bit digest conflict. These are separate from the
observations. The recorded run checked 77 distinct assertions with
native release, sanitizers and Wasm. Each of seven Wasm edits failed
an assertion. See [rotation evidence](rotation/evidence.json).

## Publishing and signer floors

The publisher binary reuses the same K archive and generated bindings
as the library. The driver has no second dispatch table. It asks K for
an arm and gives the original Rust effect the borrowed argument strings.
The differential harness retains the pinned match patterns and guards
and substitutes observable tags for effect bodies. It checks exact
Rust refusal triples for the checked increment, policy and signer floor.

One early run trapped on a freshness string shorter than the prefix.
An explicit length guard before each eq_at fixed it. The first call
audit also found that repair entered the origin implementation but
no publishing operation. K now computes the lower time bound using
the signed head before origin recovery. Both publisher cases with
a trust bridge reached the new entry. The two in-file qualification
tests are checked from their cfg(test) boundary. Their surrounding
production source changes in scratch.

On 91ed8193 the publisher alone certified 367 checks and retained
195 residual checks. The three execution modes and Wasm agreed on
672 vectors plus the private suite. Twelve million generated inputs
agreed. Two early mutation attempts trapped on guard removal. The
final 101 edits each failed an assertion. All 24 independently sampled
edits were refused. The [individual runs](publish/oracle/case-replay.json)
recorded 3 ledger calls, 4,241 total calls in the three publisher cases,
and 235 total calls in the two qualification cases. All six entered a
publisher operation. The full stock suite passed 96 cases with 108 of
121 required entries called. Populated ledger input, stage naming and
the binary entry point account for four new missing calls.

### Trust backup receipt

The next publisher build verified 453 sites and left 243 residual.
The reference extracted both the original encoder and receipt comparison.
Each case first compared all 225 bytes, with a nonzero K destination
to detect padding errors. It then varied one of the four counters,
three digests, timestamp tag or padding, length, signer presence or
signed bytes. The receipt must be validated before a missing signer
is classified. Loading can accept a more recent floor while still
requiring a new backup. Equal counters require the identical receipt
digest. The original K signer-floor comparison handles monotonicity.

Eighty new vectors and one million generated cases brought publishing
to 752 fixed, one private and thirteen million generated comparisons.
The final check rejected 139 deliberate mutations by assertion and 30
independent samples. All six publisher cases reached K. The joined
overlay passed 96 tests with 87,844 calls to 110 of 123 bindings.
It wrote one receipt and checked two. Every one of the 123 single
omissions, a complete skip and a stale artifact failed the audit.

## Closing the hourly retention gap

The Rust test only started pack_test.py. A helper linked to the same
K library now accepts the retention count and archive name loans from
a scratch pack.py. The Python record loader remains the original.
The sidecar uses the generated bindings after instrumentation. The
fingerprint includes the scratch Python implementation. The harness
checks byte identity of both test files. No Rust or Python test was
added to the original count.

The hourly case ran 27 Python tests with two existing platform skips.
It made eight limit and seven membership calls. All 31 archive and
eight target cases reached K in isolation. The run recorded 25,089
archive calls and 7,401 target calls. The full toolchain run passed
96 cases with 87,879 calls to 112 of 125 bindings. Early success in
any single binding, a stale artifact and a complete skip were detected.
The 13 previously uncalled bindings remain uncalled.

The new standalone corpus contributes 55 limit decisions and 123
archive membership decisions from the original packer. All 1,696
archive vectors plus the private suite passed the three execution
modes and Wasm. The 14 added targeted edits each failed their chosen
assertion. All six sampled changes to the retention source were refused.
This resolves the earlier Python-only gap. Windows PATH lookup and
junctions still need their native hosts.

### Publication stage and actual files

The pinned origin.rs and the K driver both ran against identical host
imports. The controlled oracle compared sequences of calls, confirmed
byte prefixes, visible rename state and refusal triples. A short write
followed by a failure exercises cleanup after several acknowledgements.
A write error combined with an unlink failure tests preservation of the
first error. The second run compared 16 pairs of fresh directories,
including the mode and contents left after replacement, cancellation,
a destination directory, a link, a non-directory handle and a 65,537-byte
write. The link target was unchanged and no stage name leaked.

Publishing now has 898 fixed vectors, one private suite, fourteen million
generated comparisons, 197 targeted refusals and 36 independent samples
refused. The publisher certified 514 sites with 250 residual. The joined
workspace passed all 96 tests and counted 87,864 calls to 112 of 126
bindings. The original tests never call this new stage entry. Its
evidence comes from the controlled and live comparisons. Platform
mapping, backing storage and refusal text still cross the Rust bridge.

## Compiler 335a4d45

The seven small graphs in the lane blocker log now compile for edit,
flag, nested and arena. Private helper imports, sums and owner methods
are still refused. The record test reads the declarations in the
unchanged types.lsrk. It calls a sibling with each of the 26 record
types, checks the original 145 fields, then edits and checks them all.
It also checks signatures for immutable and mutable slices of each
row type in separate modules. A native Rust harness calls the generated
bindings with empty inputs, empty outputs and two distinct rows. It
checks every copied field, the unchanged neighbor and both refusals.
The value and edit tests run under laser test and on Wasm.

At e9af9bcb9 the seven alternating [process pairs](oracle/bench-335a4d45.txt)
for 500,000 unsigned Mach-O checks had median times of 7.251 ms for K,
3.056 ms for Rust and 3.143 ms for the second Rust control. Median
process peak RSS was 6,062,080 bytes for K and 6,045,696 bytes for each
Rust process. These single-operation figures include the ABI call.
They say nothing about end-to-end packing or downloading.

### Reading concatenated archives

K consumes every member in order, validates the optional fields and
checksums and counts the output before requesting memory. The second
pass writes into an isolated suffix of the output loan. A grow request
carries the preceding verified prefix. A corrupt member never publishes
that prefix. A bounded read that reaches the cap refuses before exposing
more bytes. This matches the pinned read path under Read::take.

Base snapshot 006 supplies CRC32. The four vendor/asset-bake modules
supply the bit reader, stored blocks, fixed and dynamic Huffman tables
and code decoders. The public asset decoder expects a zlib envelope
and a known raw size. The toolchain uses the same private helpers but
a local block loop and gzip framing. A malformed back-reference
initially returned a DEFLATE error in K and a checksum error in Rust.
The pinned streaming reader starts with zero-filled history. The K
reader now models the leading zeros and subsequent overlap separately
for each member. A sampled edit at exactly ten header bytes survived
the original truncation cases. Ten invalid bytes exercise the complete
header rejection and now catch that change.

The K reader contributes 209 fixed cases and one million generated
comparisons against flate2. Direct native cases cover 65,535 and 65,536
nonzero bytes before a filename terminator. The joined suite reached
the new entry 151 times. Rust still handles gzip encoding, reading
tar fields and manifest deserialization.

### Backup evidence

The K job verifies legacy signatures by requesting rows one at a time.
For length-bound receipts it requests the same hash observation as Rust
before comparing the selected prefix. The oracle compares the prefix
length, the complete receipt bytes and the result or refusal. K also
checks the entire backup command output before accepting a confirmation
line. A valid line followed by malformed UTF-8 must fail. Three explicit
vectors rebuild space-padded responses at 65,535, 65,536 and 65,537
bytes in every test mode. The native comparison also covers two million
generated cases. The invoking process and receipt-file effects remain
in Rust.

### Optional trust-state reads

The pinned load function receives controlled inputs through its normal
read interface. K and Rust request the same path, 32 KiB cap and
invalid-file code. The completion distinguishes absence, an error and
the bytes to decode. Thirteen live Unix pairs include a leaf symlink,
a directory symlink, a non-file, malformed bytes and the exact size
boundary. The test also compares one million generated completions.
The loader and codec select the five diagnostic messages in K. The
adapter still transfers fields to the trust crate's Rust structure.

### Catalog history index

The first catalog implementation scanned backward for each commit.
The new sibling uses three K arenas. It holds the commit byte spans
in XtcSpan rows, the most recent row in a linear-probing table and
one link per row to the prior equal commit. A matching hash alone
never authorizes withdrawal. The stored span must match the complete
incoming name. Reverse traversal marks each covered suffix once.
Expected lookup cost is linear over the history. Colliding input can
still force quadratic probing. The caller supplies sorted heads and
materializes the final pins.

The first 659 observations were retained. Eight more include a table
where all 32 distinct names start in slot 127, forcing wraparound, then
repeat in reverse. Two native comparisons use 4,096 distinct commits
and the same inputs followed by every seventeenth commit. One proposed
fault always stored the first slot index. A history repeating the first
entry did not expose it. Repeating the second entry after a different
commit catches this mistake. The group check now mutates the sibling
itself and restores its exact bytes after each refusal.

### Catalog row checks

The pinned derive_rows callback can fail. A sequence gap must prevent
the read, and wrong record bytes must prevent the parse. The two-word
job now makes those requests in order. Base SHA-256 covers the original
record bytes including any whitespace. Decoding the expected digest
requires lowercase hex. The parsed core must match the complete string.
The Rust driver still borrows the heads, returns the callback or parser
error unchanged, and materializes pins and part maps.

The isolated harness calls the original derive_rows function. It compares
the requested sequence list and the first refusal or resulting core
digest and byte count. The first attempt omitted the required parts map
in the input record. Even the intended success cases failed. Adding the
empty map restored a positive control. The fixed cases cover nineteen
variants at three positions, including a read failure and successful
hashing followed by a parser refusal. Each of the 29 additional seeded
edits failed the corresponding Wasm comparison. A million generated
rows vary the digest and the nineteen variants. The largest index and
short job and reason loans are checked inside K.

### Hourly qualification

The original Hourly::passed_legs returns a BTreeSet only if every
command passes, all counters agree, every unit is nonempty and at
least one tuple is covered with no repetition. K now checks that
decision and orders the tuples by the varying fields. A heap over the
caller-provided ordinal buffer avoids allocating strings or rebuilding
the repeated scope for each unit. The output stays private until the
last extraction. The Rust bridge creates the caller's set from the
accepted rows. Combining multiple hosts and checking the independent
requirements manifest still happen in Rust.

The harness lifts the original Hourly method and compares both the
returned set and the ordinal order. Native checks include 1,024 and
4,097 descending units, together with one million generated records.
The 77 fixed cases include empty and NUL-containing names, different
scopes, incomplete records, failed commands and rotated inputs.
An early comparison can reject equal rows before extraction. Omitting
that shortcut leaves the final equality check, which still rejects
each duplicate. The other surviving edit is unreachable after the
shortcut. See publish/mutation-survivors.tsv.

Two earlier mutation selectors matched new functions as well as their
original targets. The catalog run stopped on the ambiguity before
changing either site. The selectors now include the following ticket
assignment or the exact passed-status literal. Both still produce the
original edits. The component writer also has a private round trip at
the longest spelling, debug-symbols, which caught three sampled changes
missed by the payload-only replay.

The first publisher overlay placed LegInput after the qualification
test module. The Rust tests passed but the independent case collector
rejected the modified file suffix with `changed tests in qualification`.
The overlay now puts the helper before impl Hourly. All 8,767 bytes
from the test marker to the end of the file match the pin. The audit
still compares the full suffix.

### Signer and timestamp limits

A missing timestamp hash is legal when merging legacy floors. The
same absence is a conflict when a retained marker claims the exact
checkpoint sequence. The guards therefore have separate comparisons.
The signer guard first checks the active domain, channel, version and
pinned chain member. In ordinary mode a missing migration or a stale
floor fails before either merge. In repair mode the targets merge can
succeed before a timestamp conflict. Rust retains the changed targets
even on that error. K updates the outputs in that order and moves the
clock last.

The harness runs the three original functions from trust_publish_floor
with public Rust metadata. It compares every modified counter and hash,
the refusal ID and the exact diagnostic bytes. There are 186 fixed
signer observations and 45 timestamp cases, including u64 limits,
multiple failures and non-ASCII labels. Two million generated inputs
vary the counters and hash suffixes. The private test also refuses
19 malformed loans. The sibling graph still uses Rust to authenticate
the metadata and select the matching snapshots.

A wide test helper with four loops passed the three test builds but
failed the Lean cutpoint check on Wasm. A standalone reduction in the
lane's friction log shows that removing one spare array changes the
proof outcome. Splitting the copy and comparison loops keeps the full
argument list, buffers, state checks and refusal assertions.

### Rename, final sync and recovery

A failed rename preserves its source as well as any other staged
metadata. A failed sync has no rename source to preserve. The finish
job distinguishes those outcomes and invokes observer hooks in the
same position as the instrumented Rust installation. An observer
failure after rename has the same recovery obligations as a directory
sync failure. At destruction, a missing directory produces no requests.
Otherwise the job consumes each remaining stage even if a preceding
unlink failed.

The harness uses the original four methods with a recorded host.
It compares requests, returned errors and the stages left in the
prepared handle. The 184 fixed operation traces include the test
hooks, ordinary calls without hooks and errors at every unlink.
Another 64 observations vary the two kinds of irreversible commitment,
all sixteen combinations of retained or failed names, empty names and
the root version limits. The forward message uses the original cause
and preserves failed and held stage names in order. An empty string
still occupies a slot. K disarms the owned stages only after writing
the complete message.

Two million generated comparisons and all 248 new fixed observations
matched. The unmodified Rust suite made 3,763 finish and cleanup calls
and 120 forward recovery calls in the direct trial. The adapter retains
the actual file descriptors and owns the outer choice of whether a
root or checkpoint has been exposed. Immutable linking, replacement of
witness files and timestamp unlink still run in Rust.

### Independent test and mutation observations

The archive collector now launches all compiled cases separately.
It compares every test source with the pin and checks the test module
through end of file for local, HTTP and qualification. This distinction
matters when an overlay replaces production functions earlier in the
same file. Appending a line to each of those modules, payload_tests
and tests/archive in a disposable copy triggered five refusals.

On macOS, fifteen cases supplement the earlier 81. They are the nine
payload cases, the loopback fetch, three local tests and two HTTP tests.
The trust-store remedy case in http.rs requires Linux. The working
directory test in local.rs requires Windows. The collector checks the
number of declared tests and the number of executable tests separately.
All 96 cases in seventeen suites reached the linked K library in the
individual run. The sum of those call counts was 89,244. The ordinary
parallel test run recorded 89,229 calls. In particular the live FIFO
reader polls until a deadline. Two runs of the HTTP cases had 141
and 151 calls. The gate checks the results, selected operation counts
and which bindings were reached. It does not require identical totals
for a variable number of polls.

The nine implementation groups have 1,411 distinct mutation selectors
within their respective graphs. Seven further mutations target rotation
traces. The independent kmutate run sampled six edits in each of 84 K
files. At compiler 335a4d45 it found 492 refusals and twelve equivalent
changes. The corresponding mutation-survivors.tsv rows explain the
two PE changes, one target policy change, two storage changes, two
transport changes, two archive changes, one origin change and two
qualification changes. The sweep logs include the original source line
and the modified expression. No malformed build counts as a successful
targeted comparison.

Storage through publish now share a fault runner. Each job copies the
private modules too, since some changes target the catalog sibling and
the signing graph needs its private test functions. A change with a
previously observed input must fail the same numbered assertion, looked
up by the SHA-256 of the current input row. Everything else runs the
whole replay. The two workers have private source and Wasm directories.
A negative trial rejected a build failure, a different assertion and a
surviving change. A two-edit trial in each of eight groups then matched
the expected sixteen refusals, including a catalog sibling edit.
The combined driver also compares the actual compiler and checker
binaries between groups to detect a deployment during a long run.

A second [seven-pair run](oracle/bench-335a4d45-origin.txt) after the
origin changes measured 9.607 ms for K, 5.334 ms for Rust and 5.429 ms
for the Rust control per 500,000 checks. Median peak process RSS was
6,062,080 bytes in K and 6,045,696 in each Rust arm. Other checks were
active on the shared host. The Rust control varied from 3.064 to
9.061 ms. The difference between the two baseline runs is too noisy
to attribute to the origin changes.

### Rotation after moving the signer checks

The first aggregate after moving signer enforcement passed seven stock
and seven linked cases, then stopped at the rotation count comparison.
The preparation case had 21 external merge calls where the original
record showed 23. The two missing merges now run inside the signer.
Regenerating the original inputs would have hidden that difference.

The scratch recorder now captures each signer input and published
result. It checks the binding log for exactly one entry per actual
call, including the signer. In the observed run, 311 marker, 120 merge
and 53 signer calls agreed with those logs. One successful repair with
a floor combined both merges. The reference recomputed the new floors
from the captured inputs. Both hashes and sequences agreed. The two
logical operations bring the total to the original 433 without adding
any host calls. The committed rotation vectors are unchanged.

Five separate trace edits changed a published target digest, changed a
timestamp sequence, removed a signer, removed the proposed floor and
removed a merge. Each edit failed before replay. With the original
trace, 433 pinned and 433 fresh operations plus six controls gave 77
distinct assertions on all three builds and Wasm. All seven seeded
faults were detected.

## Joined result at 335a4d45

The full `./check.sh` run used Rust 1.100.1 at Exact3 fa6a2bcc.
Each of the nine separate group commands returned zero. The linked
payload run passed its differential checks. The native joined build
certified 6,210 sites and kept 2,969 checks. Across the nine
implementation groups, the three K builds and Wasm agreed on 8,283
fixed inputs and nine private protocol tests. The native generators
compared 86 million inputs. All 1,411 targeted edits were refused.
Rotation separately refused seven edits. The 92 vendor K files were
byte-identical to their origins, including base snapshot 006.

Each of the 96 unchanged Unix tests passed and reached K in isolation.
The ordinary run made 91,762 completed calls through 124 bindings.
The isolated cases made 91,777 calls. Moving the scratch directory
changes the number of path components visited. For example the two
earlier linked runs differed by 2,504 xtc_entered_step calls. The
identity checks on the test files, source graph, linked artifact and
five case reports all agreed. The binding controls rejected each
single missing call, a complete bypass and one stale artifact.

The integration phase still returns 1. The uncalled host entries were
xtc_admit_step, xtc_client_confirm, xtc_client_step, xtc_ledger_accept,
xtc_ledger_line, xtc_publish_main, xtc_publish_name, xtc_publish_stage,
xtc_release_decode, xtc_release_read_reason, xtc_roots_text,
xtc_update_age, xtc_update_receipt and xtc_update_text. K-internal
calls to the release decoder do not exercise its host binding.
The separate oracles do not replace evidence from a caller.

The exact-cli dependent made 31 K calls through nine bindings.
It passed 166 cases and failed every_cli_id_is_produced_by_its_fixture
at cli/tests/fixtures.rs:237. The unchanged Rust fixture has the same
failure. Its persisted-state wording differs from the message emitted
at cli/src/ops/release.rs:990. The earlier packed web trial had 1,041
passes, 46 failures and 250 ignored cases, including missing Node
tools and size or digest mismatches. See [CLI output](oracle/cli-diagnostics.json)
and [web output](oracle/web-failures.json). Neither dependent qualifies
the toolchain for rung 3.

The [inventory](oracle/inventory.csv) contains 46 original files with
25,967 physical lines. Rung 2 covers the tested portions of 28 partial
source files and 14 replayed tests, together 25,487 lines. Four files
with 480 lines stay at zero. The remaining Windows tests need NT
lock streams, reparse points, a native x86-64 bootstrap, cmd.exe and
where.exe. The Unix side of the lookup helper ran. No file earns a
higher rung. Rust still owns parts of archive creation and decoding,
typed state, signing, network execution, durable installation, catalog
verification and recovery. The per-file notes name the remaining
boundary. Crash injection demonstrates process recovery only.

## Standalone payload and Unicode recheck

Building payload separately from archive and transport exposed two
missing test imports. The standalone production build had no use for
the component decoder or writer. Adding both to the production import
list triggered LSR0202. Omitting them from the replay gave LSR0102.
The harness now adds the names only to the payload test graph. Both
the isolated and combined mutation preflights check the same seeds.

A byte-identical dependency can still carry stale data. The API's
tc_escaped table had 1,809 classification transitions. The pinned Rust
compiler produced 1,825. Their symmetric difference has 100 endpoints,
covering 12,976 scalars. U+0558 was the first mismatch. Before correction
the native formatter wrote 24 bytes for the unknown target error.
Target::parse returned 19. The payload formatter now toggles the 50
differing intervals after consulting the unchanged API table.

The check compares the public Rust refusal with the K length and bytes
for all 1,112,064 Unicode scalars. It verifies a sentinel immediately
after each output. Nineteen new directory vectors cover 257 distinct
scalars at and adjacent to transitions. The initial 459 binary and 60
directory observations stayed byte-identical. The isolated payload
graph matched all 538 observations on three K builds and Wasm. The
28 seeded edits include making the transition bound strict and
inverting the interval parity. A new six-edit sample of message.lsrk
was also refused in full.

The root check treats a missing ledger or a child that exits successfully
without writing a new report as a failure. I removed, duplicated and
misassigned rows in disposable ledgers, copied a row into the root and
damaged a header. All five changes failed the scope check. Reports
with unchanged timestamps, a different compiler, a failed run, zero
Wasm cases, a short generator or missing mutation commands failed the
receipt check. Group source and ledger hashes can be rechecked without
rebuilding with `python3 -B oracle/review.py`. A red integration gate
still returns a nonzero exit.

## File leases on 335a4d45

The shared lease is an ordinary imported record. The publisher lends
the slot a new generation on open, revokes it at close and borrows it
again for the prepared name. The K state machine owns retries, the
commit point, first error, cleanup and the terminal Drop response.
The original Rust in toolchain/src/origin.rs is bypassed in the overlay.
Its adapter now converts OS results, lends initialized buffers and
performs individual requests. This is the first complete production
row at rung 2, covering 88 lines.

The two shared tests passed on native, sanitizer, Pilot and Wasm.
Seven invalid calls were refused without publishing a result. The first
sampled sweep loosened two preconditions that the positive tests never
violated. The ABI probes now exercise zero slots and zero roles. The
six fresh lease edits and six stage edits all failed. A retired lease
also masked the original unknown-operation test. The replay now
separately checks the retired generation and an invalid operation with
a fresh slot. The publisher check refused all 284 edits after this fix.

The isolated publisher replay matched 1,282 cases, 17 million generated
inputs and 16 live Unix pairs. Six independent controls bypassed or
substituted the stage, name and text calls and failed their operation
or byte comparisons. The joined build with RUST_TREE unset reported
6,233 Lean approvals and 2,975 residuals. The joined Wasm replay
(`./check.sh mutate` with unchanged inputs) also passed. This leaves the
separate integration requirement in force.

## Unix path storage

Signer::record_path now borrows a K path row and byte loan. The original
method, extracted unchanged, matched one million generated joins. The
corpus includes raw high bytes, zero, trailing separators, an empty
suffix, absolute names and non-ASCII components. The check compares
the bytes directly and retries with a loan one byte short. An ordinary
Path equality check could mask spelling differences.

A sampled edit copied the old root even when the new name was absolute.
The path itself matched. A root just longer than the replacement changed
a byte past the advertised end. The new sentinel exposed the edit.
The final six edits to each of paths.lsrk and record_path.lsrk were
refused. The combined native build reported 6,240 approved and 2,987
residual checks. The joined Wasm replay and both standalone path tests
passed. The enclosing publish.rs still drives key loading and signing.

### OriginCheckpoint

The floor compares typed XtcCheckpoint rows over independent digest
loans. The frozen record in types.lsrk is unchanged. Eight invalid
calls cover invalid field counts, lengths on both sides of each digest
size and out-of-range projections. Two relaxed preconditions survived
before those controls. The final sweep refused all six changes to each
of the shared module and publish/floor.lsrk. The standalone three-arm
test and Wasm check passed. The joined native build reported 6,236
approved checks and 2,985 residuals, and joined Wasm replay passed.
The full publisher check passed 1,282 fixed cases, 18 million generated
comparisons, 16 live pairs, six altered or omitted calls and 284 edits.
These checks cover the representation and conflict decisions. Durable
storage and signing still keep the enclosing Rust files partial.

### PreparedOriginTrust

The frozen XtcPrepared supplies typed ownership of the directory
and three optional stage names. The ABI still stores four mask bits
between requests. Acquisition now validates presence and rejects
duplicates before writing the mask. Drop removes the next name before
issuing the host request. The observer bit survives each removal.

Two standalone three-arm tests and the Wasm probe cover all 128
combinations of flags and held slots, plus acquisition sequences.
All eight invalid calls preserved the output sentinel. All 18 edits
to the prepared module and the stage and finish drivers were refused.
The joined native build reported 6,236 approved and 2,984 residual
checks. Wasm replay and 1,528 fixed origin comparisons passed.

The first full run stopped when edit 158 dropped the only use of an
import. A compiler error is insufficient evidence. The revised edit
calls discard and changes its result. The revised mask edit also keeps
its import. The same replay assertion 478 rejected all four changes
158 through 161. The full rerun passed 10 million generated comparisons
and refused all 219 targeted edits.

### CommitRecord

The release parser now binds a typed XtcCommit only after decoding
and resolving duplicate keys. Its six fields index the decoded word
table. The shared bind checks all 28 spans, including absent entries.
A bounded subtraction checks the length even for u64::MAX. The first
sample relaxed a redundant test on the first word of a pair. I removed
that conjunct and tested the remaining checked index with one word left.
A targeted edit initially skipped optional components but still checked
the mandatory core. Restoring the original wrong behavior also skips
an unnamed core. The original assertion 542 rejected that edit.

Two native three-arm tests and the Wasm probe passed, including ten
bad-call checks. Six edits each to the shared module and record parser
were refused. The previous record parser sample at line 73 was an
equivalent edit after JSON key validation. The new sample replaces it
in the current ledger. The joined native build reported 6,245 approved
and 2,995 residual checks. Joined Wasm replay passed without Rust.

The full transport run passed 850 comparisons on the three native
arms and Wasm, ten million generated comparisons and 185 targeted
mutation refusals. Rust still projects the table to an owned map when
the surrounding API requires it.

### Origin sync callback

XtcSync carries the pending operation, site, ticket, observer choice
and the operation that failed. A private sum and match decode the
persistent site. A private function parameter specializes the success
continuation for ordinary or observed installation. Host I/O and test
hooks remain calls requested by K. The stage and origin paths use the
new operations. The witness and immutable-root calls still need their
outer Rust transactions to move.

The five sites, both observer modes and both host outcomes passed on
the three native arms and Wasm. Each case also tried a stale ticket,
a different pending operation and a duplicate completion. Four invalid
site calls preserved the sentinel. All six edits to the callback and
all six to the origin finish driver were refused. All 1,528 origin
cases replayed, and the seven adjusted mutation selectors were each
rejected by the same pinned case as before.

The joined native build approved 6,256 checks and retained 2,997
runtime checks. Wasm replay passed with the Rust source unset.

The complete origin run then found a missed edit. The existing
failure assignment now only handles non-sync calls, but its pinned
case failed during sync. The check now mutates both assignments.
Assertion 373 catches the lost rename failure. The original assertion
413 still catches the lost origin directory sync failure. The two
separate controls raise the origin manifest to 220 entries.

The rerun passed all 220 targeted edits, 1,528 fixed comparisons
and 10 million generated comparisons with the updated sync handler.

### Deadline

Clock samples use a single process-local monotonic epoch. Rust
translates an Instant to seconds and a normalized fraction relative
to that epoch. A deadline before it has a separate flag. K checks
the order against the current sample, borrows a second where needed,
and preserves success at exact equality. Both timeout words are
unchanged on expiry. The worker, direct download and remaining-time
adapters now consume that K result.

A separate random stream left all prior generated inputs unchanged.
It added one million comparisons against Rust Duration::checked_sub.
All 11 million transport comparisons passed. Harvest reproduced the
850 committed cases byte for byte. The three-arm replay, Wasm replay
and the standalone test passed. Seven invalid calls preserved the
sentinel. The six edits to each deadline file were rejected, as were
the three new targeted edits to the ABI. The joined native build
reported 6,261 approved and 3,001 residual checks. The joined Wasm
replay also passed with the Rust source unset.

### Origin

The XtcOrigin row now chooses local head, optional metadata, record
and archive requests or their remote equivalents. Its binding refers
to the single borrowed location and deadline slots for this route.
The caller still owns the actual URL, directory and HTTP policy.
The route retains the origin kind and requested object, size and
exactness between calls. The private replay rejects a completion
that changes any one of them even if the ticket is current.

Four bad-call controls, a three-arm test, Wasm, all 850 transport
cases and all twelve sampled changes to the shared module and route
driver passed. The changed route edit was caught by the original
assertion 406. The joined native build reported 6,271 approved and
3,001 residual checks. Joined Wasm replay passed with no Rust tree.
The first combined run passed each group and the joined comparison,
then failed integration. The original 96 tests called 124 of the
140 bindings in that build. The CLI passed 166 and failed one fixture.
That run started before the new transport and sync checks landed.
A new full run is required to bind these sources to fresh evidence.

### Archive

Each decoded archive pin borrows a 64-byte digest span. XtcArchive
retains the declared length, with a 512 MiB inclusive upper bound,
and may subsequently hold the data and file-set IDs. A pin in use
cannot be rebound. The outer release decoder checks the lowercase hex
alphabet. Catalog and publisher ownership of unpacked bytes is pending.

The shared test passed three arms and Wasm, including four invalid
contract calls. The joined build reported 6,272 approved and 3,002
residual checks and the Wasm replay passed. The 850 transport cases
passed and the pinned upper-bound edit failed at assertion 529.
Two sampled edits to record.lsrk survived. The outer JSON parser could
hide a local error at the part boundary, and well-formed string tokens
always supplied the correct span end. A private test now passes an
inconsistent end to the unquote step and an empty part object directly
to the part parser. Both added targeted edits failed on assertion 1.
The final sweep refused all six sampled edits to each of the shared
archive and record modules.

### Parts by name

The installer borrows the part values in manifest order and uses
xtc_part_lookup for both the initial pin check and the fetch. The
API converts each name to a component ordinal. XtcPartIndex stores
the one-based value row per ordinal. Replacing a key preserves the
count. Removing it clears both its presence bit and its slot.

The Rust BTreeMap comparison covered one million inputs, including
repeated names and absent parts. The 13 million generated archive
comparisons passed and all 1,905 committed inputs were unchanged.
The standalone test passed all three arms and Wasm. Fifteen invalid
calls were refused. A stale nonzero slot with no presence bit now
checks the lookup guard. The removal helper checks its own precondition
before calling the private lookup. Each admitted name needs at least
seven input bytes, so a u32 byte loan can never produce the reserved
0xffffffff row index. I removed a redundant length guard. The final
six sampled edits to each file were refused. The joined native build
reported 6,283 approved and 3,006 residual checks. Wasm replay passed.

### OriginFloorState

The three fields in XtcOriginFloor now carry the result through a
checked edit. The recovered state changes only on success. The
published reader enforces a three-word output. The prior equal-time
assignment survivor was equivalent, and its original site moved.
Preflight and the mutation runner now resolve targets across the
entry source and listed sibling files. The same seven pinned cases
caught edits 17 through 23, including the relocated computations.
The 1,528 fixed comparisons, three-arm and Wasm probe, three invalid
loan sizes and six sampled edits per changed module all passed.
Joined native reported 6,282 approved checks and 3,006 residuals.
Joined Wasm replay passed.

### ValidatedOriginChain

The overlay lends the verified digest rows to K for lookup. Metadata
IDs remain handles to exact-trust values. The K view checks list shape,
predecessor presence and the full version before narrowing to an offset.
One million cases against the extracted root_digest method include zero,
first, last, missing and high-word versions. All 11 million generated
origin comparisons passed and the fixed transcripts were unchanged.
The standalone test, four invalid calls and two six-edit sweeps passed.
Joined native reported 6,287 approved checks and 3,010 residuals.
Joined Wasm replay passed.

### Signatures by key

The public key index computes one-based signature ranks and duplicate
selection. It preserves the first ID in catalog and supports the last-ID
policy in trust publication. Rust still calls ring. No private key is
passed to the index. A million generated comparisons checked each policy
against an ordered Rust map across a mixture of inputs. All eight
million catalog comparisons passed. All 724 fixed cases replayed.
The standalone test and five invalid calls passed. A sampled shape
edit exposed writes before refusal. The new sentinels caught it.
The final sweep refused all twelve changes. Joined native reported
6,307 approved checks and 3,038 residuals. Joined Wasm replay passed.

### Prepared catalog

The publisher now uses XtcPreparedCatalog and XtcPageInstall across
the directory and file operations of the original install method.
The pinned method and the driver had identical results and host traces
in one million generated trials, including failures and empty history.
The publisher reproduced 1,282 vectors with 19 million generated cases
in all. Standalone native and Wasm passed with four invalid calls
refused. All twelve sampled mutations were refused. Joined native
reported 6,317 approved checks and 3,045 residuals. Joined Wasm passed.
The combined integration rerun is still in progress.

### Origin guard regression

The combined run rejected origin mutation 16 with a Wasm status of
4 instead of the required private assertion. The changed length guard
admitted a five-word state to the new three-word writer. The private
probe now exercises the short reason buffer with a valid state first.
Both wrong-sized states and all other assertions remain. The same
mutation now fails at origin assertion 1. Mutations 17 through 23
each failed at the original pinned assertion in a focused rerun.

### Catalog record lookup

The publisher's record_of callback now borrows a digest computed once
in K and dispatches with a named comparison and a consumed source tag.
One million generated inputs compared both the complete result and
the number of signer reads against the extracted Rust closure. All
1,282 publisher vectors were unchanged. The new harvest took the
publisher to 20 million generated comparisons. All twelve sampled
edits were refused. Native and Wasm probes passed, including five
contract refusals. Joined native reported 6,321 approved checks and
3,046 residuals. Joined Wasm replay passed. The overlapping combined
run still had 19 million publisher cases and the origin guard failure.

### Resolved directory list

The joined Unix overlay replaces Vec<Place> with loans containing raw
path bytes, exclusive ends and exact identity triples. K publishes
them in order and checks the full index. A separate harvest matched
all 324 transcripts and 1,024 live resolution pairs. The new million
generated path pairs include raw non-UTF-8 bytes and absent identities.
The shared probe passed on both targets including five contract checks.
The first samples missed an inconsistent empty header and a valid empty
path on a full byte loan. Both now have witnesses. The final twelve
samples were all refused. Joined native reported 6,344 approved checks
and 3,066 residuals. Joined Wasm passed. The in-flight earlier graph
still used the original storage list.

### Signer

The joined signer loader uses the frozen signer record and checks
resource order in K. One million generated trials compared the
pinned Rust function and the overlay on the same scripted file,
lock, key owner and ledger outcomes. No private credentials were used.
The original transcript stayed byte-identical with 21 million publisher
cases. Both standalone targets passed. Six invalid contracts and
twelve sampled changes were refused. Joined native reported 6,373
approved checks and 3,079 residuals. Joined Wasm passed. The full
combined gate remains pending.

### Enrollment app JSON

The new shared index borrows the original document through the stamp
request. The publisher of the JSON primitives remains base. One million
generated trials checked complete errors and stamped bytes against the
pinned pin_from and enrollment fragments. Three extra comparisons
straddled the 1 MiB cap. The client reproduced all 874 vectors with
10 million generated comparisons. The first sample exposed missing
negative tests for the prefix and length. All twelve final changes
were refused. The shared check passed with four invalid contracts.
Joined native reported 6,408 approved checks and 3,098 residuals.
Joined Wasm passed. The other readers retain distinct error contracts.

### Compiler change and receipt publication

The fresh combined run stopped after signing because the tools changed.
After merging e8e8008207, the lane and compiler sources agreed on
3214567e49a7c269f30b969994aa3e2fde1541a2. Every one of 94 K vendor
files still matched its originating source. A new full run began
under that pin. The previous checks remain historical measurements.

Backup receipt installation had one million generated comparisons
against the pinned tail of Backup::run, including all staging, persist
and sync failures. The 1,282 publisher vectors stayed byte-identical
with 22 million generated comparisons. Native and Wasm probes passed
with four rejected invalid calls. Six shared and six publisher edits
were refused. Joined native reported 6,431 approved checks and 3,089
residuals. Joined Wasm passed.

### Authenticated signer comparison

The five live words now bind an authenticated floor. Nine targeted
edits moved from array indices to named fields with identical witness
values. The original mutation of the digest lengths exposed the internal
contract before the private assertion. Header-only invalid calls now
precede both full checks. The same edit fails at origin assertion 1.
A zero timestamp pin also distinguished an initially surviving sample.
Both targets passed 1,528 vectors with 11 million generated comparisons.
Nine invalid calls and all twelve sampled edits were refused. Joined
native reported 6,428 approved and 3,089 residual checks. Joined Wasm
passed. The combined run is in progress.

### Verified catalog

Rank 22 covers catalog.rs and main.rs, 1,475 overlapping lines.
K binds the first page and the last link, reverses the page order
and runs a stable bottom-up merge over the borrowed API pin indices.
The adapter supplies row boundaries, buffers and the serde conversion.
The full pinned tail matched one million generated comparisons and
a 1,024 by 64 catalog. Tests distinguish equal-sequence ties within
and across pages and sequences beyond u32. The standalone probe passed
native and Wasm with five rejected contract violations. The first
sample exposed an untested 1,024-page bound. Added that boundary to
both suites, then all twelve sampled edits failed. The 724 fixed
cases, nine million catalog comparisons and joined build and Wasm
replay passed on 3214567e (6,453 approved, 3,106 residual).
The rotation preflight first reported xtc_receipt_install missing.
Include backup.rs and trust_ledger.rs in its source scan so both
direct calls and calls via xtc_publish are subject to the same audit.
The ordinary suite and dependent gate are reported separately.

### Signer trust ledger

Rank 23 covers trust_ledger.rs and publish.rs, 1,434 overlapping
lines. K controls optional loading, verification, rollback checking,
staging and durability. The Rust driver retains the buffers and
performs the requested signing and file operations. The pinned load
and commit bodies and the real adapter agreed for one million pairs.
We compared errors, the old and new pair, visible bytes and the order
of operations with scripted signing and storage. The group replay
passed 1,282 fixed cases. The harvest passed 23 million comparisons
and 16 live stage pairs. All 12 sampled edits failed. Renaming the
initialization loop index preserved a unique target for publish
mutation 150. All 1,430 selectors resolve. Native and Wasm passed,
including four rejected contract violations. Linked Lean on 3214567e
reported 6,470 approved and 3,106 residual. Seven rotation tests
passed stock and overlaid, with 433 fixed and 433 fresh traces and
seven refused mutations. No private key was used for the mock.

### Complete cache marker

Rank 24, four files and 1,419 overlapping lines. The published view
keeps the exact eight-word marker layout and the last-wins sorted
stamp index. It checks spans, order and optional fields before
binding. Binary lookup returns the original stamp slot. All three
native arms, Wasm, four bad contracts and six sampled changes passed
their checks on 3214567e. Linked build and Wasm replay still pass
(6,470 approved and 3,106 residual). The group adapters still keep
the Rust Complete through restamp. This interface is published only.
The full harness and saved report review now also require separate
two-target evidence for every published but unadopted module.

### Ledger durability

Rank 25 covers ledger.rs and publish.rs, 1,329 overlapping lines.
The two producer paths now request separate ordered operations.
The permit passes by move and is consumed once before head exposure.
The K row is private to the locked transaction, not a serialized
credential. One million comparisons with the pinned settle and
append bodies checked all sync locations, private stage mode, bytes
and failures. The publish harvest passed 24 million comparisons,
the native and Wasm replays passed 1,282 cases, and all twelve
sampled edits failed. The shared probe rejected four malformed
contracts. The linked build on 3214567e approved 6,478 sites with
3,107 residual. All seven stock and overlay rotation tests passed.

The Update 7 test invocation audit found one named K entry per command
in the ten groups, the shared probes and the root. Each requires a
successful process and checks its test count. There is no multi-file
command that used to skip a later file.

### Signed head ledger

Rank 26 covers 1,329 overlapping lines in ledger.rs and publish.rs.
The K cursor checks each slot and requests the latest commit first.
Frame length is computed before the host lends a tail of its Vec.
The K call fills the complete tail including the line terminator.
The authenticated ReleaseHead array still belongs to the API owner.

The pinned lookup and append prefix matched one million cases with
duplicate names, empty commits and absent rows. The publish harvest
passed 25 million comparisons. The 1,282 native and Wasm replays
passed. The first probe missed an inconsistent phase and cursor.
Added both combinations before rerunning all six shared samples.
Those and all six bridge samples were refused. The maximum u64 cursor
and two invalid phase contracts ran in the probe. The linked build
and Wasm replay passed on 3214567e, with 6,487 approved sites and
3,111 residual. See BLOCKERS.md for the imported u64 precondition.

### Held objects

Rank 27 affects 1,322 overlapping lines in origin.rs and publish.rs.
The existing origin inspection supplies the tag and the entire u64
size. The caller now requests a read only for a regular file of the
right size. The typed result controls whether to stage and which
notice to retain. One million comparisons with the pinned Pending::new
checked operations, exact outcomes and errors, including a size that
differs by 2^32. The harvest passed 26 million comparisons, 16 live
pairs and six altered stage controls. Native shared and Wasm probes
passed and refused six bad contracts and twelve sampled mutations
across the two new files. Linked build and Wasm replay passed on
3214567e with 6,487 approved and 3,112 residual.

### Staged immutable object

Rank 28 covers the same 1,322 lines as Held. The K stage transition
borrows the existing name, consumes the staged handle once, and asks
for a notice only when a different object was observed and the
rename succeeded. Compared one million transfers with Pending::install
including the observation, exact printed text and error. The group
harvest passed 27 million comparisons, 16 live pairs and six altered
stage controls. Native and Wasm replay passed 1,282 cases. Four
contract violations and all twelve sampled mutations were refused.
The linked build on 3214567e approved 6,487 sites and kept 3,114
runtime checks. Wasm replay and all seven stock and overlaid rotation
cases passed, including the 433 live traces and seven trace mutations.

### App exchange stage

Rank 29 covers 1,309 overlapping client lines. The shared protocol
owns the 45-byte name, creation mode, final mode, transfer and cleanup.
Native and Wasm passed, including all failure positions and six bad
contracts. The six sampled changes failed. Joined build and Wasm
replay passed on 3214567e at 6,487 approved and 3,114 residual.
The app journal still retains its Rust guard, so the interface is
published without adoption credit.

### A single-use app exchange commit callback

Rank 30. Three client files, 1,309 overlapping lines. The no-op
and cache actions use named callbacks selected by a stored tag.
The host still owns the guard across early returns.
The standalone native and Wasm checks passed, including invalid
contracts. All six samples were refused. The unchanged joined graph
passed build and Wasm replay on 3214567e, 6,487 approved and 3,114
residual. This is a published interface without production credit.

### The publisher host dispatch callbacks

Rank 31. The two binary sources cover 1,249 overlapping lines.
The selected action is stored as a tag. A private operation parameter
chooses the stream and exit status. The real non-Unix entry point
remains untested on this Mac.
The standalone native and Wasm checks passed, including invalid
contracts. All six samples were refused. The unchanged joined graph
passed build and Wasm replay on 3214567e, 6,487 approved and 3,114
residual. This is a published interface without production credit.

### Ordered object installation and sync in K

Rank 32. The publisher is 1,234 lines. This queue handles
empty and nonempty archive sets with or without a pending record.
Tested failure at every step and both directory syncs.
The standalone native and Wasm checks passed, including invalid
contracts. All six samples were refused. The unchanged joined graph
passed build and Wasm replay on 3214567e, 6,487 approved and 3,114
residual. This is a published interface without production credit.

## Joined check on 3214567e

The effective pin was 3214567e49a7c269f30b969994aa3e2fde1541a2.
It matches the Update 7 rollout, the lane environment and the
integrated compiler sources. The older header at the top of
COMPILER.md still names dc92ac9b. The full run checked both executable
digests between groups. All 94 local K vendor files matched the
corresponding owner copies, including base snapshot 007.

[SEAMS.tsv](SEAMS.tsv) tracks 77 interfaces. Through rank 32, 26
have a production caller, five are published without adoption and
the signing key remains with its external owner. The 31 available
interfaces touch 27 distinct original production files. Their
overlapping waiting counts are not converted-line totals. The only
new complete production row is toolchain/src/origin.rs with 88
lines. The Unix stage has 16 live comparisons and six distinct
omission or substitution controls in addition to its scripted cases.

### Reproduction and results

Use the environment and commands in [README.md](README.md). On the
same locked Rust tree, `./check.sh` passed all ten group checks.
The linked native and Wasm differential checks passed. The library
had 6,487 Lean approvals and 3,114 residual checks. The frozen 26
records retained their 145 fields. Both targets passed the record
loan tests, including 52 invalid native row calls. Across the 31
shared modules there were 35 three-arm tests and 163 rejected
contract violations on Wasm.

The nine implementation groups ran 8,302 fixed comparisons, 103
million generated comparisons and 1,430 targeted mutations. Count
the linked payload repetition only once. The target diagnostics
also matched all 1,112,064 Unicode scalars. The rotation group
checked seven unmodified cases against both libraries, 433 pinned
and 433 fresh traces, 77 distinct inputs, six controls and seven
rejected mutations. The group reports retain individual commands,
hashes, seeds and counts.

Run `python3 -B oracle/review_sweeps.py` to reconcile each implementation
file with its six samples and the reasons for survivors. The
[pin inventory](oracle/sweep-pins.tsv) records 110 files measured
on 335a4d45 and 21 on 3214567e. Earlier samples were retained for
unchanged sources. All 786 source lines match. Of these, 776 edits
were refused and ten were equivalent on their valid domains. See
the [root](mutation-survivors.tsv), [archive](archive/mutation-survivors.tsv)
and [publish](publish/mutation-survivors.tsv) explanations.

The seven alternating [benchmark pairs](oracle/bench-3214567e.txt)
used the release binary linked by the full check. For 500,000 Mach-O
checks the medians were 6.980 ms in K, 2.781 ms for Rust and 2.742 ms
in the Rust control. Median peak RSS was 6,094,848 bytes for K and
6,062,080 for both Rust runs. This is one operation on a shared host.

### Failed integration gate

Both `./check.sh` and `python3 -B oracle/review.py` exited 1. The
[combined report](combined.json) identifies only the joined gate.
The [linked evidence](evidence.json) records 96 passed and zero failed
for exact-toolchain. All 96 tests in 17 suites reached K when rerun
individually. The ordinary and isolated runs each recorded 92,905
completed calls. The audit rejected all 162 single omissions, an
all-skipped artifact and a stale artifact. The original suite
reached 137 of 162 bindings. The remaining 25 cover storage admission,
client confirmation and updates, release decoding, read errors, TLS
text and publication. The review prints each symbol and its owner.

The exact-cli dependent made 31 calls across nine bindings. Cargo
returned 101, with 166 passed and one failure in
every_cli_id_is_produced_by_its_fixture at cli/tests/fixtures.rs:237.
The stock control also returned 101. The implementation emits
"The candidate failed the compatibility check" while the fixture
expects "The candidate failed the persisted-state compatibility check".
The reference remains untouched. The supplementary packed web failures
and Windows host limitations recorded above also remain unresolved.

The repository check passed 22 tests and validated 2,288 references in
337 design documents. Open owner requests are in [NEEDS.md](NEEDS.md).
See the group coverage files and the lane BLOCKERS.md for the work
remaining in the 27 partial production files. The four Windows-only
test or support paths remain at rung 0. Nothing is promoted to rung 3.

## Handoff and payload traversal on 3214567e

GROUPS.tsv now leaves payload with the lead and rotation complete.
Storage, transport, signing, archive, client, catalog, origin and
publish each have a directory, an independent check and an existing
ledger. They are ready for a new owner. The lead runs those checks
in scratch. When a scratch result differs from the owner's report,
the linked evidence identifies the copy under oracle/rechecks.
Case reports from the joined run also go there. A missing scratch
report cannot fall back to the previous run. Testing the selection
with equal, differing and absent reports covered all ten assignments.

### Interfaces

All 77 ranked entries have definitions. Of these, 27 have at least one
production caller and 50 await adoption. Fourteen new sibling modules
cover the remaining 46 previously open entries. They include storage
for signed file times, archive and directory cursors, transport
callbacks, catalog verification, exchange recovery, trust state and
qualification tuples. Each is listed in [EXPORTS.md](EXPORTS.md)
and assigned to a caller in [LEAD-NOTES.md](LEAD-NOTES.md).
A key request identifies a generation, ticket and message loan.
The test never loads or signs with a private key. A gzip writer row
controls write and finish progress. Compression itself remains open.
The [external requirements](NEEDS.md) still apply.

The 45 shared suites passed 66 tests on native, sanitizer and Pilot
and their Wasm probes rejected 282 malformed calls. The first sweep of
the directory stack missed an empty name that ends exactly at the end
of the loan. A four-byte zero length prefix now tests that boundary.
The ordered file table tests the difference between 4,095 and 4,096
entries. The surviving tar cursor edit is equivalent because a header
needs 512 bytes even when the cursor equals the end. The updated sweep
has 859 refusals and 11 explained equivalences in 870 samples across
145 K sources. Of these, 108 unchanged files retain their 335a4d45
results and 37 were measured on 3214567e.

### Payload

The shared directory stack binary-searches the current frame in
descending order. The walk pops the least sibling first, including
after a recursive call. The comparator mutation now edits the imported
module and is restored after each replay. The original directory
replay caught the reversed ordering on Wasm at directory 2.
The first isolated verify rejected an unused base_compare import after
the move. Removing it restored the standalone build. Both edited
payload files refused all six independently sampled changes each.

The new native order probe passed with both the standalone and linked
libraries. It checked 1,048,576 stat requests and 1,032,192 reads in
16,384 synthetic trees against Rust PathBuf sorting. Another 256
runs stopped at a symlink or reparse point. The Rust driver keeps a
Windows name's original UTF-16 units beside the encoded sort key.
K normalizes the archive spelling after stat. The test uses synthetic
Windows attributes on macOS. This machine has no Windows Rust target
or NT host. A job still needs one u32-addressable byte loan. Neither
native Windows nor larger inputs receive completion credit.

The standalone payload check passed 538 fixed cases, six live pairs,
11 million generated comparisons, 1,112,064 Unicode scalar checks and
32 targeted mutations. Lean approved 1,943 sites with 917 residual.
The separate build without RUST_TREE approved 6,510 sites with 3,120
residual. The stock exact-cli fixture test still exits 101 at
cli/tests/fixtures.rs:237 on fa6a2bcc. The pinned message differs by
the word “persisted-state”. No reference code or expectation changed.

### Fresh integration results after handoff

All ten groups passed. The nine production groups recorded 8,302
fixed comparisons, 103 million generated comparisons and 1,434
refused edits. Rotation separately matched seven cases on 433 live
and 433 pinned traces. The 77 distinct replay inputs caught all seven
rotation edits. The compiler, hashes, case reports, coverage and active
interfaces reconcile under `python3 -B oracle/review.py`.

A first stock run outside Git failed the archive packaging case.
The packaging test asks Git for tracked inputs. Creating an indexed
scratch copy resolved the missing index, but Cargo initially reused
a binary whose compiled manifest path still pointed at the original
tree. A fresh target directory for the indexed stock tree fixed that
second problem. Python progress markers could prefix a libtest name,
so the runner captures the two output streams separately. The
comparison rejects missing tests, renamed failures and incomplete runs.

The stock and overlay toolchain suites both passed 96 of 96. All 96
isolated cases reached K. The overlay called 137 of 162 required
bindings in 92,905 calls. The five public payload entries each caught
a build that called K and then returned the stock answer. The 162
omission probes are a separate check. Other groups still need their
own discarded-answer checks. The CLI overlay made 31 calls across
nine bindings. Both CLI builds passed 166 and failed the same fixture.
The [joined check](combined.json) and report review both returned 1
for the 25 uncalled bindings. One belongs to storage, three to transport,
five to client and sixteen to publish. The common CLI failure is
recorded separately from that gate. No coverage row was promoted.

The new [seven pairs](oracle/bench-handoff-3214567e.txt) use the
optimized joined library for 500,000 unsigned Mach-O checks per sample.
Median times were 9.358 ms for K, 3.201 ms for Rust and 3.571 ms for
the Rust control. Median peak RSS was 6,062,080 bytes in K and 6,045,696
in both Rust runs. Repository checks passed 22 of 22 tests and checked
2,305 references across 337 design documents.

## Imported arrays and the payload file loan on 3214567e

[observed] The probe in oracle/records.py lends a two-row local
destination to a sibling and checks both the copied value and its
untouched neighbor. All 26 declarations in types.lsrk work this way
on the three test arms and Wasm. Each function needs just one source
and two destination rows. Reusing the numeric declarations avoids a
duplicate definition. Private helpers, sums and owner methods still
need their original module. BLOCKERS.md contains the seven retests.
The binding layouts remain frozen.

[observed] The old directory protocol held a sentinel, every path and
the entire current file in one u32-indexed byte slice. For a single Unix
entry named a that left 4,294,967,282 bytes for the file. Rust copied
the just-read Vec into the same buffer. The new protocol leaves the
Vec in place and lends its bytes once per completion. K compares the
length, chooses the parser and preserves the selected error. The file
remains available for the size and fill passes of the diagnostic.
The stack request saturates at u32::MAX before reporting exhaustion.

[observed] The standalone check passed all 35 targeted changes,
538 fixed comparisons, 11 million generated cases, six live pairs
and the full scalar scan. Lean approved 1,945 sites with 913 residual,
compared with 1,943 and 917 previously. The five new synthetic file
sizes straddle 2 GiB, the former one-character limit and u32::MAX.
They use an anonymous zero mapping. Rust and K agree on every field
of the malformed Android ELF error. K also produced the expected
kind, failure status, unchanged name and lifetime for each directory
read. This only touches the beginning of each loan. Actual files or
name pools at 2^32 bytes and above still require a paged protocol.

[observed] The [live benchmark](oracle/bench-walk-3214567e.txt)
alternates four processes in rotating order over one 32 MiB regular
file. Eight runs per arm yielded the following medians. The previous
bridge came from the merged tree before the file-loan change. Both
builds used the same compiler, source fixture and machine.

| Arm | Milliseconds | Peak process RSS in bytes |
|---|---:|---:|
| Rust | 3.608 | 39,657,472 |
| Rust repeat | 3.832 | 39,657,472 |
| Previous K bridge | 6.745 | 73,187,328 |
| Separate file loan | 4.737 | 39,600,128 |

[inferred] The drop in peak memory is consistent with eliminating
the second copy. This measures cached filesystem reads on a shared
host. The file needs no parser and the run does not establish a
general speedup for binary validation.

[observed] The first 40-fault walker sample rejected 36. Two
guard changes, a cancellation change and a check of an unused
completion word survived. New private tests cover all three short
loans, cancellation with an outstanding read and a successful open
with an unused error pointer. Repeating exactly the same 40 edits
rejected all 40 at the fast stage. No generated comparison or Rust
build ran for a fault. The separate cache controls detected changes
to ten inputs, a changed compiler pin and a refusal edited to success.

### Optional parts deadline on 3214567e

The first combined run with a separate file loan passed 96 stock
cases. The overlay passed 95 and failed
`seeded_optional_parts_share_the_origin_deadline`. The subprocess
returned the expected timeout and failed the assertion at
toolchain/tests/archive.rs:638 that the first cache directory exists.
The parent printed that child's failure inside its own output.
The raw log contains two FAILED summaries for this one test.
The comparison now counts a captured exact-test subprocess only once,
retains its parent's failure and rejects an incomplete report.

See oracle/deadline-failure.txt for the original assertion. Using
the same two Cargo test executables, each with
`--exact seeded_optional_parts_share_the_origin_deadline --nocapture`,
all five pairs passed in alternating order. The first reply is delayed
by 480 ms on this host. The timeout is 800 ms. Every overlay rerun
logged 945 completed K calls including 31 to xtc_payload_step. See
oracle/deadline-pairs.json. The isolated results do not determine
whether the miss came from load, expiry or cleanup ordering. Neither
the original test nor its deadline changed.

[observed] A new root check in the lane checkout used the same
800 ms deadline and test threads. Stock and overlay each passed
all 96 original cases. All 96 separate case logs were nonempty.
The ordinary suite and isolated cases each recorded 92,905 completed
calls and the suite reached 137 of 162 required bindings. The
separate deadline case logged 913 calls. The earlier failure remains
unexplained. Neither a change to the fixture nor an automatic retry
is part of the check.

[observed] The separate checkout build with RUST_TREE unset approved
6,512 sites and retained 3,116 runtime checks. The independent
payload and joined builds each agreed with PathBuf order over 16,384
synthetic trees, 1,048,576 stat requests and 1,032,192 reads. Another
256 cases rejected links or reparse points. The combined build also
rejected all five public entry controls that called K and discarded
its answer.

### Joined checkout result

All ten groups passed. The nine production groups agreed on 8,302
fixed comparisons and 103 million generated inputs. The independent
checks validated 1,437 saved Wasm refusal records. This cycle included
fresh runs of the 35 payload, 279 archive and 52 signing edits. The
linked build separately rejected all 35 payload edits. The rotation
suite replayed 433 fixed and 433 fresh traces, with seven fresh edits.
The [combined report](combined.json) still records a failed join.
The CLI ran 166 passing cases and one common diagnostic fixture failure
on both builds. Its names, exit status and failures matched stock. The
original toolchain suite still lacks 25 calls. See LEAD-NOTES.md for the
specific bindings and each owner's follow-up. No coverage row advanced.

### Native and wasm32 build from a clean integration clone

[observed] A fresh local clone of port/exact3 at aa4e82d684f ran
`./check.sh build` in 19.422 seconds with RUST_TREE unset. The
command stopped after emitting the native library and bindings. The
Wasm build in the full differential run uses a different entry with
test probes. It cannot certify a Wasm build of the production entry.

[observed] Fast-forwarding that clone locally to 64c9e44f8f and using
empty target and compiler cache directories took 35.628 seconds for
`./check.sh build` on 3214567e. RUST_TREE and EXACT3_PIN were unset.
PATH guards rejected Cargo, rustc, rustup and Node. A compiler wrapper
recorded three calls, required --lean and the same xtc.lsrk each time,
and forwarded only verify and build to the pinned compiler. The working
tree was clean before and after the command. A second run with the
ordinary compiler path and that same cache took 33.049 seconds and
reproduced both outputs byte for byte. The local merge leaves the
coordinator's branch untouched.

| Output | Bytes | SHA-256 |
|---|---:|---|
| xtc.lsrk | 317,213 | 3ead3fe23d4c0205582a4c35a834825c4dce0251fc710f0ffda940e85c3d3306 |
| libxtc.a, traced, SDK 27.2 | 895,864 | 5672ae0b07c47a5ec10ec012a5fe707868e556a1bf61aece21be91fdbfff9654 |
| libxtc.a, direct, SDK 26.5 | 895,864 | 9f013f6cca4d17de6008166e51a98c220446612b40d7b1d3cb14658d3cea9497 |
| libxtc.wasm | 629,701 | 0e50cdd3c166d3ef6b9ff2f15cb5077e1618d105d500ef1c2bb2ec433f94e4d7 |

[observed] Running directly in the clean integration clone at 6510c073c5,
with a second empty cache and target directory, took 28.180 seconds.
The ordinary lane build took 25.907 seconds and matched that direct
build byte for byte. The first archive comparison against the traced
run failed at byte 15,013. The outer Python launcher supplied the
Xcode SDK setting, while direct invocation selected the Command Line
Tools SDK. Across all 46 objects the only differences were the SDK
and minimum OS fields of LC_BUILD_VERSION and the corresponding
archive member names. The Wasm file, bindings and entry source were
identical in all three directories. These SDKs target different OS
versions. Use the same SDK and a fresh compiler cache for comparisons.

Both targets had 6,607 Lean approvals and 3,169 residual checks. A
separate comparison of the native names from `nm -gU` with the function
names from `WebAssembly.Module.exports` found the same 459 names. These
include all 177 public group functions and all 90 functions in the
18 modules still awaiting production callers. The test-only rotation
group contributes no second implementation. No K test or Rust build
runs inside the fleet command. A separate driver check omits the
replay fixtures and rejects a missing group, failure at each of the
three commands and a successful compiler that leaves no Wasm output.

[observed] The initial attempt to import all 90 functions failed with
LSR0202 on unused imports, starting with xtc_appstage_new. The
[assembler](oracle/joined.py) now joins the definitions once, retaining
their own imports and leaving out the probes. Each group still tests
the graph its production code calls. Rotation links the full archive.
The presence of an export does not establish a live call.

The new build branches changed the digest of oracle/check.py. Against
9436cd721b, the Python syntax trees after selecting the non-build
branches matched. The previous input digests, sources and 35 ordered
refusals in each payload replay were verified before recording both
keys and the original receipt digests in [seed-locks](oracle/seed-locks.json).
The walker sample moved from input digest
523bf8fd5969670257370e79bbcdbecabd3c98a04459cf3aa919923cb31f6d20 to
the [new digest](oracle/sweep-inputs.json) with the same compiler,
K, vectors and 40 results. No K source or vector changed for this build.

### Integration after the build change

[observed] The separate full check took 25 minutes 13 seconds. All ten
groups passed. The nine production groups verified 8,302 fixed cases,
103 million generated comparisons and 1,437 cached refusals. The joined
replay verified 35 cached payload refusals. The rotation check linked
the same whole-crate input digest as the cold build and passed seven
original cases, 433 fixed traces, 433 live traces and seven fresh edits.

Stock and overlay each passed 96 original toolchain tests. The overlay
logged 92,845 calls to 137 of the 162 required bindings. Running those
96 cases separately reached the same symbols in 92,851 calls. The
additional calls were three xtc_bundle_step, one xtc_transport_remaining
and two xtc_transport_step. The optional-parts deadline case passed in
both modes. Both CLI runs passed 166 tests and failed only
every_cli_id_is_produced_by_its_fixture. The overlay logged 31 calls.
The [combined check](combined.json) and the saved-report review both
returned 1. The 25 uncalled bindings listed in [the lead notes](LEAD-NOTES.md)
still block rung 3. No coverage row changed.

### Storage and transport at 9103dc16d5

[observed] The next integration branch added 75 storage files or
changes and 49 in transport. Its clean `./check.sh build` exited 1
with `ValueError: transport must stage the dependency xtc_download.lsrk in its join.order`.
The parent also had to read storage/imports.lsrk once and stage the
complete, parent and index definitions. I retained the low-level
assembler pinned by both groups' sweep manifests. A temporary module
search path in [production.py](oracle/production.py) supplies the
shared files without changing the base snapshot. The isolated entry
and every imported module match each group's evidence hashes.

[observed] A clean local fast-forward to 6dced5f31b built both targets
in 22.198 seconds with empty target and cache directories and no
RUST_TREE. Both reported 6,949 approvals and 3,407 residual checks.
The entry SHA-256 was c73f74c5f24404fc67f5f48c7bd7a933bad70ebad8dee93b84c39dcf223efe98.
The native and Wasm export sets agreed on 467 functions, including
185 public group functions and 65 from the remaining 13 modules with
no callers. A separate Cargo build compiled all test binaries against
the new bindings. The adapter now requires 165 symbols, including
xtc_place_chain, xtc_cache_pack and xtc_cache_payload.

I verified storage's pinned inputs and 234 retained samples and all
15 transport file receipts. The consolidated ledger covers 150 K
implementations, 1,125 refusals and 13 documented equivalents.
The storage import list has no executable K. The old storage notes
in the root survivor file now live in the group's own ledger.
The archived walker log records 40 fast refusals and zero slow runs.
I verified its previous digest against e6b97b9ee9, then compared the
isolated assembled files, all vendor K, scripts, vectors and verdicts
before recording that stage explicitly. A change to a different
group no longer invalidates these isolated results. No retrospective
claim covers an edit that reached the slow stage.

### Second clean build and the first joined audit

[observed] The toolchain tree at 31a620780c and 9103dc16d5 was
37b9deacd0988c59c47dcfef4d7b0520045470c3. A clean checkout of the
newer integration revision reproduced the missing xtc_download.lsrk
exception. After a local fast-forward to 2d45ee53a4, the same build
with empty caches, empty targets and RUST_TREE unset took 162.93
seconds under load. The source, bindings, native library and Wasm
matched the earlier 22.198 second build byte for byte. Both targets
reported 6,949 approvals and 3,407 residual checks. The coordinator
must integrate the lead changes for the fleet checkout to see them.

[observed] Storage compared 462 fixed transcripts, eight million
generated cases, 1,198 filesystem cases and 2,663 portable NT
comparisons. It rejected all 100 targeted faults. Its 36 Unix
bindings rejected masked answers, and 45 native entries including
modeled NT requests rejected skips and changed answers. The storage
overlay logged 46,248 K calls in 96 tests. The only uncalled storage
binding was xtc_admit_step. The stock and adapted CLI each passed
166 cases and failed the diagnostic fixture.

[observed] Transport compared 869 transcripts, one private protocol
test and 12 million generated cases. It refused 210 targeted edits
and checked skip, change, probe and stock substitution at all 32
entries. Its own joined audit used the production graph with active
callers, with 6,905 approvals and 3,395 residual checks. Both stock
and overlay passed all 96 original tests. Of 93,705 completed K
calls, 11,913 were in transport. The audit reached 140 of 165
bindings. The three new storage entries ran 313, 74 and eight times.
The remaining 25 gaps are listed in [the lead notes](LEAD-NOTES.md).

The transport audit's dependent build ran out of space on the shared
disk. Stock failed compiling phf_macros and exact-core. The overlay
could not write the fingerprint for exact-engine-origin-development.
Neither failure counts as a test. Both outputs are in the transport
recheck at d5e0ebcf14. The adapter now releases the private stock target
after the last reference run and before linking the dependent overlay.
It retains both logs, names and refusal sets.

The saved-report review checks transport's failed exit separately
from its successful differential. I altered the witness, exit status,
impact digest, command digest and input digest one at a time in
scratch. Review rejected each change and verified all 210 original
builds and refusals. Removing either a storage refusal or a rejected
stock substitution also failed review.

### Completed integration retry and root check

[observed] I reran `./transport/check.sh integration` in a disposable
copy with a fresh target. The retry and the root run saved at
d5e0ebcf14 used the same adapter artifact,
ba45946f493d12d2fbb1afabda5ee1f30a644c8fe238ba55e4e7cc01ee722006.
Both stock and adapted runs passed 96 original toolchain cases.
Both CLI runs passed 166 and failed only
every_cli_id_is_produced_by_its_fixture at cli/tests/fixtures.rs:237.
The retry reached 29 of 32 transport bindings in 11,913 calls in the
toolchain suite and one transport call in the CLI. The 25 missing
bindings still failed both audits. Read the original disk failure with
`git show d5e0ebcf14:examples/exact3/toolchain/oracle/rechecks/transport/evidence.json`.

The full check took 75 minutes 55 seconds. Its combined.json records
the two failing exits, group-transport and joined. All nine
production differentials passed 8,459 fixed cases on three arms and
Wasm and 104 million generated cases. The four changed graphs ran
614 targeted edits afresh. The other five verified 870 saved refusals.
The joined graph also rejected the same 35 payload edits directly.
Rotation compared 433 fixed and 433 live traces, with seven original
tests on both builds and seven rejected mutations. The 45 shared suites
passed 66 three-arm tests and rejected 282 contract violations.

The root toolchain overlay recorded 93,747 calls. All 96 cases ran
separately in 17 suites and reached the same 140 entries in 93,765
calls. Those runs added nine xtc_bundle_step calls, six xtc_transport_step
and three xtc_transport_remaining. The CLI logged 31 calls across nine
bindings. The stock comparison matched both suites. The saved-report
review verified the group and joined results and returned 1. No
coverage rung changed. All 94 vendor K files matched their upstream
sources, including the base modules at snapshot 007.

### Identify the first broken merge before 9103dc16d5

[observed] I ran `./check.sh build` with RUST_TREE unset and separate
empty output directories at successive first-parent revisions. The
last passing parent 15b2178aa6 built native only. Storage merge
da97372815 failed Lean verification with LSR0101 on XtcComplete
and LSR0102 on xtc_complete_find, xtc_stamp_make and xtc_index_put,
among others. The aggregate had omitted storage/imports.lsrk.
Transport merge a6cfd11f88 then stopped in source.py before compiling.
Its roots import came from 2efecee85d and the deadline and route
imports from 2b6018c38b. The assembler rejected xtc_download.lsrk.
The same exception occurred at 9103dc16d5 and in a fresh clone of
31a620780c. Those two revisions share toolchain tree 37b9deacd0.

[observed] A local fast-forward of that clone to d5e0ebcf14 passed
both targets in 31.26 seconds. That includes the staging fix in
6dced5f31b. To prevent another group from needing a separate edit
to the module list, [production.py](oracle/production.py) now follows
imports from the selected groups, storage's separate header and the
shared modules themselves. The [fleet build](oracle/joined.py) omits
the inline copy of a module reached indirectly. Missing source fails
even if the target directory already contains a copy.

All files staged for the ten isolated groups, the production graph
and the whole-crate graph matched the previous twelve file lists and
SHA-256 digests. The cold lane build took 23.672 seconds. Native
and Wasm each reported 6,949 Lean approvals and 3,407 residual checks.
The entry, bindings, native archive and Wasm were byte-identical.
Both binaries exported 467 functions, including 185 group functions
and the 165 required adapter calls.

I also compiled a temporary download module calling xtc_objects_new.
The first attempt omitted its result type. Lean verification stopped
with LSR0203, missing XtcObjects. Importing the row alongside the
constructor passed both targets in 21.431 seconds. The [driver
test](oracle/test_joined.py) checks this dependency, both isolated
groups, and missing download and complete sources on a warm target.

The [walker manifest](oracle/sweep-inputs.json) also hashes the parent
assembler. I verified the old input digest
ed5fe8f2d1bf45c712a9f9f4d993afb30d054020f82e61e40035f1b64a1ec184
against d5e0ebcf14. The fast path still calls source.assemble directly.
Both assemblers emitted identical isolated files. Its scripts, compiler,
K inputs, vectors and 40 refusals matched before updating the aggregate
digest. No sampled implementation or vector changed.

### Clean checkout and Cargo target isolation

[observed] I restored the full integration checkout of 31a620780c,
fetched the lead branch from the lane checkout and applied it locally
with `git merge --ff-only FETCH_HEAD`. At 0f0b6232a4 the fleet command
passed in 22.362 seconds with RUST_TREE unset, an empty target and
an empty compiler cache. It left the checkout clean. The K entry,
bindings and both binaries matched the previous cold reference.

[observed] A separate failure occurred during transport's joined audit
after the storage-only overlay. The stock suites ran. The adapted
suites failed to link and ran zero cases. Cargo's saved script output
requested libstorage.a while the current toolchain/build.rs requested
libxtc.a. I reran the same overlay with only the build target changed.
It linked all 11 executables and the new script output selected xtc.
See [the commands and errors](oracle/cargo-link-failure.txt). The
joined overlay now has a separate target for each dependent. Rotation
uses independent stock and overlay targets as well.

[observed] In a disposable copy with a new target I reran
`./transport/check.sh integration` after the Cargo change. I checked
the [retry](oracle/rechecks/transport/integration-retry.json) against
the adapter hash, archive fingerprint, both stock logs and all 96
individual case logs. Both builds passed 96 toolchain cases. The
overlay called 140 of 165 entries in 96,293 completed calls. Running
each case separately reproduced the same counts per symbol. Of the
32 transport entries, 29 ran in 11,973 calls. Each CLI build passed
166 cases and failed only every_cli_id_is_produced_by_its_fixture.
The CLI logged 31 K calls, including one transport call. Both stock
logs were empty of K calls. The audit still returned 1 for missing
bindings. The receipt at 92cc06d202 retains the failed links
and zero adapted test counts. See [the linker output](oracle/cargo-link-failure.txt).

### Combined check with the new assembler

[observed] The full check took 50 minutes 49.54 seconds and returned
1. The [two unsuccessful checks](combined.json) were group-transport
and joined. All nine production groups matched 8,459 fixed cases on
three arms and Wasm and 104 million generated comparisons. All 1,484
targeted refusals came from saved runs with matching inputs and
commands. Rotation passed seven cases on both builds, matched 433
fixed and 433 live traces, and rejected six controls and seven edits.
The shared probes covered 26 record layouts and refused 52 empty loans.

The [root comparison](evidence.json) ran with the isolated Cargo target.
Stock and overlay each passed 96 toolchain cases. Both passed 166 CLI
cases and failed the same diagnostic fixture at cli/tests/fixtures.rs:237.
The artifact fingerprint matched the separate retry. The root suite
logged 93,712 calls across 139 entries. The 96 separate cases from 17
suites logged 93,765 calls across 140 entries. Only the optional-parts
deadline test called xtc_http_error. Five further [separate runs](oracle/http-deadline.json)
on that binary passed with 928 calls apiece, including one to this
binding. The audit preserves all 26 absent entries in the root log.

[inferred] The test allows the shared 800 ms budget to expire before
the second request. Expiry before dispatch could bypass the HTTP error
mapper. The root run had one fewer xtc_transport_url call and one
more xtc_http_reason call than the separate runs. The counts cannot
identify the actual expiry point. The earlier failed assertion about
first-part publication remains a separate unresolved observation.

### Fleet checkout after the coordinator merged the lead

[observed] Merge 571da0ac73 incorporated the storage header and
transport imports into port/exact3. After fetching that branch I
cloned it again at 2eb275736a with no local changes. I unset RUST_TREE
and used new LASER_CACHE_DIR and CARGO_TARGET_DIR paths. The root
`./check.sh build` passed in 20.315 seconds. Native and wasm32 each
reported 6,949 Lean approvals and 3,407 residual checks. No tests
or Cargo build ran. The checkout remained clean. All four SHA-256
digests matched the earlier local integration at 92cc06d202.

| Output | SHA-256 |
|---|---|
| xtc.lsrk | c73f74c5f24404fc67f5f48c7bd7a933bad70ebad8dee93b84c39dcf223efe98 |
| xtc.rs | 1d09bac7dd9e6d2ae35f89faf72f717c51364568e03546cd365907388ba9784e |
| libxtc.a | 602e7caa652e5430e1eba950658f33945aabeec6e69d5e2f99f2ecbf57ebff69 |
| libxtc.wasm | 6ba13b29313ad866046c7495aaebd797d2d6231ee261713ffe7889cebcfbc955 |

[observed] Storage also landed its [audit response](storage/AUDIT-RESPONSE.md).
The group now publishes its completed report in the build target.
The group and joined checks both use that output. The earlier sample
review counted the survivor at storage/cache.lsrk line 7 twice. It
read both the six old faults and the replacement 40-fault sample.
The [review](oracle/review_sweeps.py) verifies both sets of inputs and
uses the active samples identified by the storage driver. The three
replacement samples refused 38, 39 and 39 edits for cache, confined
and local. Storage totals 330 refusals and six equivalents. The full
ledger has 1,224 refusals and 16 equivalents in 1,240 samples.

I checked the updated route in a throwaway copy. The lead rejected
a stale result, an intermediate report without a finished one and a
report for macOS 27.0.1 against the local 27.2.1 places probe. A
matching report went to oracle/rechecks and left storage untouched.
I changed the old and new samples, sample counts and a regression
input separately. All four changes failed review. Eight further
checks rejected altered settle results, false credit for admission,
a stock call to K, a changed case count, missing regressions or
edits and a changed reference digest.

[observed] Integration at 6af607bf61 had the same toolchain tree as
2eb275736a. A second cold build in the clean clone took 21.425 seconds
and reproduced all four outputs. The lead branch independently took
21.268 seconds and produced the same bytes.

Of 94 vendored K files, 92 match their current owners. The other two
are unused trust sources pinned in transport's saved inputs. Both
match their owner at 31a620780c. The later upstream commits 9410a1f90b
and 837489be8c changed stage-two validation and added a field test.
I removed both snapshot files in scratch and compared the staged file
lists and hashes for ten isolated groups, the production assembly and
the fleet assembly. All twelve matched. See [vendor](vendor/README.md).

### Storage and transport after 2eb275736a

[observed] Storage matched the 96 unmodified toolchain cases, with
46,248 K calls. Its stock and adapted CLI runs passed 166 cases and
failed only the diagnostic fixture. The overlay logged four CLI calls.
The eight supplementary settle inputs matched stock with 48 calls to
xtc_admit_step. This was the sole missing call in the original suites.
I verified the input digest, command log and all 100 fresh Wasm
refusals against the current storage scratch receipt on macOS 27.2.1.
Storage also compared five directory entries, two app.json reads and
18 origin inputs natively. The separate replay ran 27 vectors plus
three private checks. M8, M4 and M10 failed the expected assertions.

[observed] Transport now completed both comparisons in the ordinary
combined check. In 96 unmodified toolchain cases its joined adapter
recorded 93,759 calls to 140 entries. Transport contributed 11,967
calls to 29 entries. The CLI logged 31 calls, one in transport. The
stock and adapted CLI had the same diagnostic failure. Both stock
logs had zero K calls. The missing 25 bindings still caused exit 1.
The [review](oracle/review.py) checks the adapter, source and artifact
digests as well as the stock and missing-entry counts. It rejected
four independent changes in scratch, including a wrong archive, a
stock K call, an inflated binding count and a fictitious transport call.

[observed] The full `./check.sh` took 31 minutes 17.98 seconds and
returned 1. Nine groups passed. [Transport](oracle/rechecks/transport/evidence.json)
and the final [joined audit](evidence.json) reported missing bindings.
The original toolchain suite and all 96 separate cases in 17 groups
each recorded 93,765 completed calls to the same 140 entries. This
time both included xtc_http_error. The other 25 entries are still
absent. The stock and overlay CLI each passed 166 cases and failed
every_cli_id_is_produced_by_its_fixture at cli/tests/fixtures.rs:237.
The overlay recorded 31 calls to nine entries.

The nine production groups passed 8,459 fixed three-arm and Wasm
comparisons and 104 million generated comparisons. Storage reran 100
targeted edits and the other eight groups verified 1,384 saved
refusals. Rotation passed seven cases in both builds and replayed
433 live and 433 fixed traces. The [aggregate report](combined.json)
retains both failed exits. `python3 -B oracle/review.py` reproduced
the results and returned 1. All 46 ledger rows kept their rungs.
