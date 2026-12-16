# macOS host port study

## Executable names

The workload is the literal slugs harvested from defaults_for calls in the
reference sources and tests plus seeded ASCII, Unicode and fallback cases.
A Rust binary links the unmodified crate for the committed vectors. For
timing and the million generated strings, bench.py extracts the same
executable_name method verbatim into a one-field carrier and builds it
with rustc -O. Only this method runs inside the measured Rust loop.
K validates UTF-8 using unmodified base snapshot 006 text.lsrk, filters
bytes into a caller loan and returns the required count. The binding
allocates initialized storage, truncates and checks the result as UTF-8.
A short loan may contain unpublished bytes. No retry is needed at the
tested upper bound of max(name length, 8).

[Six raw pairs](bench.json) alternate process order. 470,000 calls per
sample emitted 3,595,000 bytes. Median Rust and K times were 21.63 ms and
34.21 ms. Median peak RSS was 2,867,200 bytes for Rust and
2,785,280 bytes for K.
That includes runtime and fixture storage. It cannot isolate allocations.
K was slower in this run. The samples are noisy, lack a same-language
control and do not measure a complete build. Keep the shipping path.

The test SDK is selected from the local package receipt only for Laser
when present. The first test link failed with the macOS 27 SDK. See the
lane blocker log for the diagnostic. No other lane files were modified.

All 94 name vectors from the linked crate and one malformed input passed
on all three arms. The committed two mutations changed results for nine
and six cases. The separate seeded sweep in oracle/config-mutations.tsv
rejected 40/40. The first rustc invocation reported E0463 because retaining
one artifact per crate name dropped alternate versions from the search
path. Keep every dependency directory in Cargo's artifact stream.

## Swift and C output

The linked harness uses the original private modules through Rust path
attributes. It compares both outputs for all 64 emitter combinations of
worker, store, Ibex, workspace, modules and discard, all eight native view
combinations, four reader combinations and four update combinations. Twelve
launch lists check grammar, duplicates, order, capitalization and empty
fallback. The first run failed two reader comparisons on every arm because
one closing brace was missing in the rule list. Restoring the byte made
267 tests pass. Empty loans and exact loans must report the same size.

The Swift and header source fragments are committed as K byte literals.
The missing Apple tool constants HEADER and VIEW_ONLY_ACK are embedded in
native_views.lsrk. The two WebView policies now come from the vendored artifact jail.
reader.lsrk applies the Mac script change to the shared CSP. These inputs are constant
at this pin. Any replacement must still match the unmodified emitters.
No host file is opened by K during generation. Repeated sizing and copying
are extra costs, especially for Swift. Timing above covers names only.

## Whole link generation

The joined K sources emit the two files from immutable selected-plan facts.
The projection order lives in oracle/adapter/flags.rs. All 257 native pairs
matched the linked reference byte for byte, including the all-on and
all-off plans and a seeded mixture with computed and literal font weights.
Two representative pairs also replay in full bytes on every K arm.
All 514 outputs replay by length and FNV-1a over every byte. The native
mutation screen uses the same compact vectors. The normal oracle always compares full bytes before recording a
checksum. The random flags stress combinations beyond admitted plans.
They cannot measure whether plan selection itself is correct.

Local stand-ins include the Apple tool captured clock and shown bindings,
header fragments, clipboard and carrier declarations, scene flag constants,
schema and contract constants, and static Swift source fragments
included by the pinned emitters. These are fixed in K at this pin. The build
uses no Rust source to recover them. Number formatting is from base 006.
Rust supplies the archive piece and object graph projections. K makes
the piece comparison and appends image source text.
A native scroll precondition failed even on the stock test binary. An early
CLI run hit a Unix socket path limit under the nested target directory.
Use the shorter scratch parent for subprocess temporary directories.

## Metadata and host effects

The plist renderer matched Rust on 32 combinations, exercising Unicode, all
five XML entities, workspace options, multiple schemes and small fractional
dimensions. Additional vectors carry 40 window outcomes including signed
zeros, subnormals and non-finite payloads, 49 identity outcomes and 18 store
outcomes. Metadata, original names and emitter vectors together passed 413
three-arm checks. At this checkpoint Rust still supplied workspace serialization and
the optional menu fragment. Both now run in K. Apple tool refusal guidance is a local constant table.
The code joiner normalizes indentation for base 006 digest and removes
imports from the joined stream while leaving all vendor files unchanged.

Publication takes a pending operation, a count of completed renames and a
sticky failed-restore bit. Host replies cannot skip an earlier rollback.
A failed restore retains staging for recovery. K now sequences directory enumeration, replacement checks and pack
inspection. The driver supplies stat results, path facts, handles and
OS errors. The paired harness compares ten publication states, three
size queries and five copies. Repeating a source at the end forces
failure after three successful installs and exercises restoration. The disk-image loop projects the result
of try_wait and elapsed nanoseconds. K decides sleep, exit or kill and wait.
The shim uses saturation above u64 nanoseconds. Digest now uses base 006
SHA-256 and radix. The initial adapter read the entire archive. This regressed peak memory
and rejected archives larger than a single loan. The new driver lends
8 KiB reads to mac_digest_step. K keeps two count words, chaining state
and a partial block. It returns a retryable short-output result before
consuming the final input. Differential tests split the 13 SHA vectors at
their midpoint and check repeated EOF, one-block and two-block padding.
The benchmark does not measure archive throughput or peak memory.

## Prebuilt host packs

The pack controller requests directory creation, reads, copies, record
construction, comparison and writes in Rust order. Import decodes before
copying and compares after staging. A failed comparison leaves the copy
in place. The paired scratch harness compares both the public result and
the bytes left behind, including malformed manifests and I/O failures.

A Value index merges repeated keys, so K reads raw JSON events instead.
The visitor accepts the four-element sequence and four-key map. It checks
each decoded key against the seen mask, requires an unsigned byte and
three strings, and consumes the closing delimiter and EOF. It keeps
a format word and three offset-length pairs into a loan no larger than
the input. The caller discards partial writes on rejection. K compares
all fields after recomputing the recipe and hashing the copied archive.
The Rust derive is invoked for diagnostics only after K rejects a packet.
If that derive accepts the rejected value, the adapter fails. The archive
recipe provider and the diagnostic text keep this file partial.

## Manifest and providers

The sorted object tape from base 006 ends at the closing brace. A first
lookup loop incorrectly treated the document length as the only terminator
and hung in the optimized test. Checking the token at the next offset fixed
it. The regression covers escaped names, last-key-wins, precedence of null,
launch handler ordering, duplicate worlds and trailing junk. K selects
the offsets of 20 fields and two derived decisions. K now reads dimensions, strings, build numbers,
protocols, optional fields and both workspace representations. Rust
still supplies serde error wording and trait implementations. It lends one u32 per source byte. An invocation does not retain
borrowed input.

Provider selection consumes two length-prefixed lists and a bit per source.
It keeps manifest order, reports the first unrecognized native source by
index and distinguishes a store-only product, compilation and a missing
provider. Bytecode, package resolution and contract declarations remain
external. Reader source classification precedes canonicalization. Resource
name checks consume an ICU-folded key from Rust. This is a real external
dependency, including normalization on case-sensitive filesystems.

The second overlay replaced links.rs on disk. One source-text test then
reported a missing areaScroll.writingSettings line, even though the emitted
links agreed. The new overlay keeps that path untouched and redirects the
module to k_links.rs. This test remains an original source assertion.
It cannot establish runtime K coverage.

## Shared providers and leases

At the latest local merge, plan literal resolution and the WebView
artifact-jail constants were available. The original copies are under
vendor/plan, vendor/apple and vendor/modules. The joiner checks the
upstream bytes. For core-plan the local build uses its parent's shared
types and the bytecode group's own dependency projections. The table
projector is copied intact from its Rust adapter. Public K query 26
enumerates app sources. Query 13 follows numeric choices for weights.
The Mac selector clamps, deduplicates, sorts and uses the dynamic fallback
after nine weights. The oracle takes the seven weight expressions and
the list template from the original worker test.

### Node selection on update 6

The adapter lends the core-plan projection once, alongside node types,
the original code pool and the schema's numeric tags. Previously it
selected relevant bindings, stored per-node state, looped over nodes and
made the final decision on each family. A private MacNode record now
holds both segment families, the window-link state, the editor exclusion
and the final form type in K. The scanner edits that record in place and
returns it by value. No heap allocation or persistent callback is needed
for this fold. Other capability queries, captured inputs, the archive
recipe and the schema projection remain mixed.

Form controls read only the first Str instruction, while the literal
helper expects a complete Str and Return. Tests cover both a five-byte
prefix and an at-read alias. The generated comparison runs the original
Reader and Opcode decoder on one million instruction bodies with every
opcode, truncated operands and trailing bytes. It found 850,924 cases
requiring form controls. The 37 projected plans include per-family
appearance vetoes, independent nodes, missing and repeated properties,
computed values and stale target suppression. The supplemental executable
compares the original private functions on five compiled Contract plans.

The first combined scan passed the three-arm tests but failed Lean's
loop cutpoint check. Separating the per-node binding scan, the menu scan
and the outer node loop let the release verifier check the same code.
The join is still needed for the private declarations in the vendored
dependency projections. No shared record is duplicated.

The host provides workspace identifier and literal columns in plan order.
K records the first match for each manifest identifier and reports a
referenced duplicate before checking missing names or roles. An empty
literal on an unrelated node is valid. A seeded length change exposed
that missing case. Workspace output also compares the serialized JSON
inside 16 plist fixtures. Sixteen additional plans vary camera and
microphone purposes, callback schemes and menu keys or removals.
Each contributes a fragment and an entitlement comparison.

Launch source requests inspect four components without following links,
open the directory, read a member and request file type only for Swift
paths. On a successful file check the shim retains a path handle.
K merges runs of doubling width by comparing the two paths at the
current cursors. The driver moves each selected handle once per pass
and exchanges buffers on request. This also orders the development
cache input, including non-UTF-8 file names. No packed module buffer
is needed. Validation uses a local arena of offsets and a max heap.
Adjacent equal maxima reject duplicates. On allocation failure the
unindexed suffix is checked against its prefixes without extra storage.
The first file error and manifest order are unchanged.
The reader comparison exercised 55 checks including invalid bytes,
links outside the app, inline content, missing roots and duplicate keys.
The resource copier retains Rust directory handles and ICU folding.
K retains destination records in a growing byte loan. Unchanged directory
prefixes can be shared, while different spellings and file overlap fail.
The table is scanned linearly per prefix. Large trees can be expensive.

## Compiler refresh and generated comparisons

The release join contained 686 distinct declarations, no repeated
declarations, no i64 slices, 5 arena constructors and a largest fixed
array of 350 elements. A source scan and focused equality tests covered
variable needles and unequal inputs. The pinned compiler also checked
unresolved calls. The wasm32 run used an 8 MiB stack and compared each
exported test result and ABI status. All 1,230 cases passed. The module
was 1,820,443 bytes with 8,709 approved and 2,059 residual checks.

The linked generator in oracle/generated.rs uses seed 0x12520041.
A separate exhaustive launch comparison checked all 97,656 lists of
zero to seven names over five letters. Rust and K refused the same
97,330 duplicate lists. The real order adapter made 13 checked K calls
during the four-path probe. A Rust sort returning the same bytes failed
the missing-call assertion. The probe runs before any dependent test.
Each of a million iterations checks the typed manifest result, worlds
presence, Rust package lookup, launch grammar, bundle identifier, identity,
store names, recipe serialization, document source, resource component,
private policy and destination checks, menu and window predicates and
submission status. The pack comparison uses the unmodified Record derive
from prebuilt.rs, comparing acceptance, decoded data and record equality.
The corpus combines escaped and repeated keys,
workspace maps and sequences, malformed strings, control characters,
deep nesting, large numbers and mixed literal types. There were 487,097
manifest refusals. Cycling through every single byte in a quoted string
also exercised 499,968 invalid UTF-8 inputs. Cases repeat at some
boundaries. The generator reports the first differing input.
The separate executable-name generator uses seed 1252.

The manifest comparison shares Rust defaults and final config validation
with the reference. Rejection wording comes from serde after the K
decision. Separate comparisons cover the K validators. Resource keys
come from ICU on both sides. The submission predicate starts after decoding.
The Apple tool and core-link providers remain mixed. In particular,
core-link maps emit_appkit to cl_target, then delegates to emit_for.
The common plan projection does not supply a complete guarded style
decoder. These results do not establish an independent full compiler,
signer or serde implementation.

## Evidence limitations

The unmodified cargo tests run in a disposable tree. Most driver and
plan code remains upstream Rust. A completed call on a test thread
shows that some of the case ran through K. It cannot establish full
ownership of that case. The trace records successful ABI returns on named test threads. Empty
cells include ignored cases, the Linux-only path, direct Swift and
source checks, and missing instrumentation. Sampling does not harvest
every input of the ignored app and hardware tests. Publication and disk
polling tests compare K request sequences to explicit expectations.
There is no full failure and cancellation trace from a stock host.

The 28 local implementation files have individual mutation samples in
oracle. The native link screen uses the recorded hashes. Other focused
screens use all three K arms. The latest 674 changes include two pack
guards repeated from an earlier sample, using oracle/pack_guards.py.
The checks refused 653 and 21 were equivalent on reachable inputs.
No change timed out. A poisoned link beyond an object's closing brace
makes the manifest loop mutation fail before it can cycle. The
mutation-survivors table gives a reason per equivalent case. The normal
check repeats two name faults, both heap faults, and the M1 and M9 mutations.
These samples cannot establish coverage of all boundaries.

An initial Cargo overlap produced E0463 in rustdoc. A nested temporary
root was too long for Unix sockets. Exclusive Cargo use and the shorter
scratch directory removed those failures. The original Swift resting
offset precondition and CLI fixture message disagreement both reproduced
in targeted tests on the unmodified Rust checkout.
The latest reference checks passed navigation and reproduced the CLI failure. Neither the pinned Rust tree nor its tests were edited.

## Native host probes

[Separate host evidence](host-evidence.json) records the same K IR hash.
The native adapter and unmodified launch walker returned identical paths
or error strings on 18 directory states. These include missing components,
hidden and mis-cased extensions, symlinks, non-regular Swift entries,
UTF-8 sorting and reversed manifest order. This volume rejected creation
of an invalid UTF-8 filename with OS error 92. That case runs at the
completion boundary only. It has no filesystem comparison on this host.

For streaming, SHAKE256 generates a deterministic byte stream. Python
hashlib supplies independent SHA-256 answers. All 118 combinations of
input length and read size matched. The largest input was 1,048,577
bytes. These supplement the Rust digest and three-arm padding cases.
They do not test a counter carry above four GiB. The benchmark was
renewed with 335a4d45 after the compiler update. Both implementations
ran on a shared machine under load.

The fifth overlay passed 126 macOS tests and failed two. The extra
failure was hostless.rs:851, which checks the actual spelling of
exact_core_plan::has_app_sources(plan) in build.rs. Replacing the call
site changed the text. The adapter now imports the K-backed query module
under the original dependency name. The compiled fallback expression
stays intact, including that query and clipboard_writer_required. The
latter uses core-plan operation 3. The overlay verifies byte equality
of test files and three inline test modules before running Cargo.

The clean integration ran 14 macOS targets with 127 passes, one
failure and 77 ignored. The stock navigation baseline passed. The
integrated run failed the resting-offset assertion at ScrollInsets.swift
line 1470 after a 0.2-second run loop. This test calls xcrun swift
directly. The Rust test file and all four included Swift sources matched
byte for byte. I reran the two navigation_insets binaries from Cargo's
Running lines with the same --exact filter in stock, integrated,
integrated, stock order. [All four runs](oracle/navigation-retries.json)
failed at that same assertion. These observations show intermittence
on the stock path and do not establish the scheduling cause.
The recorded case-level lower bound is 89 of 200, reaching every named
case in six test files. Of these 200 cases one is compiled only on
Linux. Six inline tests bring the macOS suite to 205. The adapter
checks 52 dedicated Rust test files across macOS and CLI plus the three
macOS inline test modules against the reference before Cargo.

The K release build on 335a4d45 has 3,371 Lean approvals and 2,051
residual checks, including the providers. All 1,230 replay cases passed
native optimized, ASan/UBSan and Pilot with zero fuel exhaustion.
The two name mutations failed nine and six cases. The heap mutations
failed two cases and one case respectively. The document and link
mutations each failed the required isolated case.

The fault harness injected a default return before each observed checked
FFI call. Of 61 observed operations, 43 caused original libtest failures
and 18 required a supplemental Rust assertion. The check requires an assertion
failure for each bypass, in addition to a missing completion. It also ran all 19 targeted
faults in the separate test binary, including path ordering. The original
tests received no credit for those supplemental assertions. The screen
covers observed entries and cannot establish complete ownership.

The exact-cli overlay passed 166 tests and failed one in 21 targets.
The only failure was every_cli_id_is_produced_by_its_fixture for
push.evolution-refused. Both the stock and overlay binaries omit
the word persisted-state that the expected record includes. The
unmodified dependent returns status 101. The full check exits 1.
There is no rung 3 credit. See [integration.json](integration.json)
and [evidence.json](evidence.json) for the diagnostic and measurements.
