# Web data study

## Fixed string queries

Count reads the complete trimmed module, accepts canonical decimal u16
units and visits the two surrogate halves of an astral scalar separately.
Base snapshot 007 supplies UTF-8 and Unicode whitespace. Joining it in
scratch lets Lean see the no-allocation path through base_scalar.
The unmodified private Count impl is included verbatim by the Rust oracle.
The standalone probe can compare this logic without the web build.
The Rust plan and publication still own the surrounding control flow.

The initial 47 three-arm tests include 46 oracle rows. One million seeded
pairs per function additionally exercise malformed and valid inputs natively.
The bench times 30,000 calls on the same 512 ASCII bytes, alternating order
over seven pairs. The first median elapsed times were 14.63 ms Rust and
61.23 ms K. Both processes reported 15,992 KiB high-water RSS on Linux.
Process peak includes launch overhead and is too coarse for heap claims.
K validates UTF-8 and also counts visits. Rust borrows a str. This is a
boundary baseline under shared load and establishes no replacement parity.
On the earlier 91ed8193 run the medians were 14.31 ms for Rust and
60.15 ms for K. Both peak RSS readings were 27,592 KiB. See baseline.json. Keep shipping Rust.

## Entry and fold

The scratch join uses unchanged exact-plan types, reader, opcode layout,
decoder and source classification. The view in oracle/adapter/rows.rs
flattens the plan tables for web_active_resource_inputs. The lead join includes facts/baked_arms.lsrk for guard edits.
The second facts join includes plan.lsrk and list_maximum.lsrk. The
adapter projects plan fields and maxima into the facts ABI. Mode 4
selects the first bounded nested field and emits its diagnostic.
Settlement, a complete Plan and answer transport remain in Rust. K walks derives, slots and resource
inputs, distinguishing initializer dependencies from direct reads.
It selects known resources, checks refreshes and writes, tracks the first
failure row and remaps retained positions and bytecode reads. It builds
request keys, indexes the per-evaluation answer cache and visits each
nested record type in field order. Rust still supplies PlanBuilder, calls
contract::bake, owns the Value pool, checks values outside
wire limits, formats mismatch errors and rebuilds page keys. K uses the
unchanged plan value readers and shape checks on canonical wire values.
It checks literal admission and argument bounds before folding. These are partial rows.

The appended private Rust oracle uses original methods in a disposable
copy. Eleven compiled plans match on read order, PCs, opcodes, operands,
entry status and successful selection. Initial adapter trial passed 13
app-data and three home_data tests. The missing esbuild failure also
occurred in the reference. See oracle/failures/reference.txt.

## Browser carrier

The ESM oracle appends private tests in scratch. It invokes Rust on
forbidden names, edits, dispatcher output and hook replacement, and
captures 92 cases. A further 27 cases use compiled types and arguments.
The K code heap-sorts edits by position, decreasing end and original
order. It consumes overlapping removals without swallowing a preceding
replacement. Its argument encoder uses a bounded stack of 33 frames.
It stages the exact source bytes, including the handling of copied lists
for pagination. The runtime emitter is committed K. A build never reads
Rust to generate browser code. Asset hashes use snapshot 007 SHA-256,
including an eight-byte big-endian length before each grouped module.
Selection takes one UTF-8 store with validated WebSpan descriptors.
It produces an ordered bitmap, keeping duplicate source rows distinct.

The full TypeScript path still needs OXC parse nodes, semantic references,
spans, import resolution and the package-operation graph. Static lists of
forbidden names alone cannot decide lexical scope. The unmodified alias
test reaches the missing bundler before its browser assertions. The JS
toolchain, directory resolver, local module bundling and plan attachment
remain in Rust. Browser fixture exports exercise document production,
without launching a browser.

## Evaluator and diagnostics

K uses the base JSON string decoder on a successful reply, preserving
the binary suffix. It checks the framing before the process status, then
the write result, JSON, length and hex digits. Rust launches and waits
for the child, decodes the plan and constructs
the final diagnostic with its provenance. K parses ordinary Refusal
objects into three spans. Rust still deserializes sequence forms, unknown
fields and malformed inputs to preserve the exact serde_json results.
The plan codec group has a complete Format-7 reader, but the data join
does not have a live publication owner for those K rows.

The three-word request state uses a generation, serial number and
operation tag. Duplicate, stale and cancelled completions cannot advance
a job. The evaluator waits even after a failed write. A module read
requests 262,145 bytes to distinguish exact fits from oversize input,
then closes on both success and failure. Rust keeps the OS handles.
K selects imports, extensions, path acceptance, module mode, checker
source rows and whether to use the widget plan. Type checking uses K to order
outcomes, render messages, normalize paths and convert byte columns to
source positions. The first implementation counted columns from the end
of the input for a line beyond EOF. The new test requires column four
for the three-byte string abc even when the requested line is eight.
The correction rescans the clamped prefix.

## Evidence limits

The reference helpers appended to scratch use the pinned crate's private
methods verbatim. The native probes include the Count implementation,
the original edit body, forbidden names and the Refusal definition. The
other expectations use pinned library APIs or direct Rust expressions
for individual predicates. No end-to-end equivalence follows from them. The three-arm replay checks committed
bytes and status values. Entry vectors capture diagnostic objects and
name sets but currently compare the status, selected rows and read tuples
only. The adapter consumes precomputed facts and translates the selected
row back to a Rust diagnostic. Its answer table stores Rust Values, with
K maintaining the serialized request index. No stateful cancellation,
process restart or full builder differential is claimed.

Mutation checks use kmutate seed 1, eight sampled faults per implementation
file. The per-file check compiles the transitive definitions needed by
its tests, including the unchanged reference vectors. The full replay
uses the complete facts and data join. A sample cannot establish coverage
of every branch. The first audit exposed missing tests for slot cycles,
invalid derive spans, exact-fit writes, empty JSON strings, grouped hashes,
module providers and fresh page calls. Adding tests found a cutoff where
the visited set must distinguish initializer reads from direct reads.
The explicit upper bound follows from two modes per input, slot or derive
span. Mutating the duplicate check now terminates with a refusal on the
cycle test instead of growing the work queue without limit.

The previous 197 tests comprise 176 Rust rows and 21 private tests. All
passed under optimized native, ASan and UBSan, Pilot and Node wasm32.
That Lean run approved 2,273 sites on each target and retained 1,240
runtime checks, including shared dependencies. Of 96 sampled mutations,
94 were rejected. The remaining comparisons have equivalence arguments
in mutation-survivors.tsv. The four dedicated Count mutations also failed
their tests. Passing this sample does not establish file-wide parity.

The original Rust crate reproduces two authored-data failures. The
reference and adapted build observed the same provenance digest beginning
e9c94f4f, where the fixture expects 2cdb808e. The other failure requires
rolldown/parseAst. The local TypeScript alias test fails in both builds
for missing bin/esbuild. No snapshots or tool versions were changed.

A monolithic cargo test began compiling 86 integration binaries, each of the
first three measuring 161 to 175 MiB. The older adapter run was stopped
during that compile. The clean runner now stages four targets at a time.
Running the original and linked trees against one Cargo target also
exposed stale build-script link settings (E0463). The scratch manifest
now selects a separately named adapter build script. The original Rust
copy is checked after the linked run. Earlier failed build and command
outputs remain in oracle/failures/retry and retry2. One retry erroneously
placed a fixture label in the package argument. The corrected command
appears in suite.py. The manifest and build script changes are confined
to the scratch copy.

The lead's revised join imports its owners helper. The first rebuild
failed to locate that sibling. oracle/assemble.py now puts the lead
oracle directory on the Python import path during assembly and restores
the caller's path afterwards. The earlier suite continued with its
already linked archive while the group reran the focused checks in an
independent Cargo target. The dependency updates in contract/cli/bake
cover scheduling and finite arguments. The Rust evaluator still owns
session callbacks and answers. At that point the active group had not exposed
the matching resource input spans.

The original join certified 1,445 sites and retained 757 runtime checks
per target. With the larger facts group the totals rose to 1,695 and
923. The lead's revised assembly also normalizes leading tabs to pairs
of spaces. Mixing the new assembly with the original test indentation
was rejected at the first test body. The replay harness now follows the
lead's indentation before appending the tests. Native, Pilot and wasm
all passed the same 197 cases afterwards.

The diagnostic probe links Cargo's exact-plan library and compares the
original private without_carrier body with the adapter's K call. A
matrix of six limits, six types, four paths and three reasons gives
432 native comparisons. The original record field order matters for
the first refusal. This probe is supplemental to the 197 portable tests.

The lead added the script escaper to the facts dependencies. The next
assembly included sanitize first, with a single copy of each imported
base definition. With compiler 9d7587d8 that assembly had 1,956 approved
sites. Compiler 91ed8193 approved one more on each target. The lane
records the pin separately for each integration stage and mutation file.

The initial adapter still chose the no-source return and the Rust
evaluator path in Rust. The updated adapter delegates both decisions to
web_data_specialize, passing the actual byte count once it reads a module.
The publication trace is restricted to tests, and records only each test
name and the K result category. It never substitutes for the publication
assertions. A separate live-replies rejection in app_data_tests calls
Replies::read directly before any data entry, so that file remains
uncredited. The formatter and invalid-manifest cases in authored_data
also fall outside the K entry points.

## Wider crate run

The original guard-only adapter ran the library, doc test, dependent
and assigned integration cases. Eight additional batches completed
on 9d7587d8. These 32 targets passed 205 tests, failed 22 and ignored
41. Counts exclude authored_data. They include Caltrain home and must
not be added to the filtered counts. The interrupted ninth batch
passed the nine llp1184_web_p2 cases before starting the mechanism
matrix. It was stopped during every_mechanism_and_pair_publishes after
the compiler and the adapter changed. No total includes the unfinished
batch. Of the 85 additional integration targets, 53 sit outside the
eight complete batches. See oracle/failures/old-matrix-interrupted.txt.

Batches 1, 3, 4, 5 and 7 report failures. The browser and delivery
tests include denied sockets in the offline harness. Other failures
include the cold-scroll source anchor, browser and JS runtime behavior
(including missing structuredClone), drawing diagnostics, changed
publication hashes, size caps, list declarations and a style script
parse error. No reference parity is claimed for the wider set.
The scope rerun checks the assigned cases, exports, dependent, web
library and doc test. It keeps the crate result incomplete.

The subsequent lead merge added facts/list_hint.lsrk to the join without
changing the data group or its providers for guards and list diagnostics.
The additional functions emit long-list publication metadata. The earlier
K replay and native comparisons used that assembly with 2,273 approved
and 1,240 residual sites per target. The older integrated tests and baseline
used the preceding assembly with 1,957 approved and 1,030 residual sites
per target. Both use 91ed8193, the same Rust pin and the same 197 cases.
The new run uses the same archive for replay and integration.

Running the benchmark originally removed the staged replay file because
both modes used one assembly directory. The benchmark now stages its
assembly under a separate subdirectory. The compiled archive matched
the corresponding replay archive byte for byte.

The adapter traced six ordinary publication tests, two browser exports
and four Rust evaluator fixtures. Each of the 12 tests in the original
publication file passed. Both controls with no source recorded the K
no-source branch. The direct literal comparison recorded a Count parse.
The 12 names and result counts are under the app-data, browser-fixtures
and rust-fixtures entries of rung3. These establish replay only. The
checks still use Rust for settlement and document publication.

## Replay on 91ed8193

The compiler pin is 91ed8193 and the pinned Rust toolchain is 1.100.1.
The original 176 rows match. The join verifies 2,480 approved sites and
1,328 residual sites per target. The replay adds private checks for
dynamic needles, the literal query limits and mutation policy, cancelled
and repeated completions, source selection, evaluator refusal fields,
canonical wire conformance, import classification and module mode.
The edit test now supplies a malformed byte in each input separately
and splits valid two-byte scalars at both ends. The response tests
distinguish an undersized digest destination from a wrong digest length,
an empty string from a missing field and a second object from whitespace.

The silent-result review found no undeclared calls, repeated declarations
in the joined program, f32 arithmetic or Slice[i64]. Byte comparisons
with run-time needles now have equal and unequal cases. The wasm32 run
uses the same generated replay as the native and Pilot arms.

The native generator runs a million iterations with seed 0x62af9c31b85ed121.
Each calls 19 entries. The request and cache checks compare record
bytes, lengths, truncation and name order. The bytecode probe checks the
first bad PC. The conformance probe decodes the same value bytes before
asking the original Plan about membership. Wire tests generate missing,
unique and repeated hook sites and compare with the original private
bodies. Argument tests use the real types and one fixed field name.
Feature flags are independent inputs, so the tests say nothing about
their derivation in the publisher. The generator compares ordinary
Refusal objects and malformed object status, leaving compatibility
diagnostics to Rust. Count has a separate million iterations per entry.
These 21 million comparisons have overlapping inputs and cover only
the selected interfaces. No floating-point output is compared.

The omission probes exercise all 54 generated Rust binding names used
by the adapter. A control checks one nondefault result, then a private
binding returns the type's default before calling K. The same equality
must fail for each such binding. These controls are separate from the
Rust differential and the integration tests. They establish sensitivity
to skipped calls at that boundary only.

The first sample rejected 99 of 104 mutations. One was equivalent
and four revealed omissions. See oracle/failures/audit-steer.txt.
The new private cases rejected all 16 samples in esm.lsrk and
protocol.lsrk on rerun, bringing the total to 103 rejected and one
equivalent. The remaining change in runtime.lsrk adds an unreachable
zero case after writing an opening quote. The older heap comparison
in mutation-survivors.tsv was outside this sample.

The unmodified Rust build repeated the same three failures on 1.100.1.
The refreshed lead join at 7ed7c602af generated the identical 722,812
bytes for sanitize, facts and data. The isolated replay and integrated
build also agree on the native library hash saved in evidence.json.

The 91ed8193 run reached eight four-target batches with 205 passes,
22 failures and 41 ignored. That run stopped during the mechanism
matrix after the 335a4d45 compiler update. Only completed batches
count in its checkpoint.


## Source and answer storage on 335a4d45

The source registry stores sorted, unique byte spans with an optional
type. Insertion uses a lower bound in a private arena. Only known rows
enter the registry. A later source declaration replaces the earlier
type, preserving the last insertion of the Rust BTreeMap. The frozen
triples and the answer tape live in per-entry buffers supplied by the
host. The adapter reconstructs the returned BTreeSet from selected
loans because it is part of the Rust interface. It no longer constructs
or looks up the source-to-type map.

K decodes each checked answer with the plan reader before choosing its
storage. Canonical values are stored as length and bytes. Values that
cannot be decoded from the wire remain opaque to that reader. A zero
length marks a host handle into a separate vector of those values.
Rust materializes Value on a cache hit. This preserves the evaluator
interface and still leaves the live callback, acceptance of non-wire
values and settlement outside K. Nothing here implements a Contract
engine.

The generated comparison now includes the original set and map
semantics, repeated source names and the distinction between canonical
and non-wire answers. Each of the four added entries was compared a
million times. The initial private registry test incorrectly described
a span ending exactly at the input limit as invalid. The corrected
input starts at seven with length two in eight bytes. The original
failure is in oracle/failures/probe-registry.txt.

On 335a4d45 the joined build verifies 2,546 sites and keeps 1,364
runtime checks per target. The 209 cases include the 176 original
rows and 33 private tests. The independent build with RUST_TREE unset
passes the same replay, and all five repro files pass laser test. The
58 binding probes include four new entries for source and answer data.
That seven-pair benchmark gave medians of 10.14 ms Rust and
41.50 ms K. Both measured 29,024 KiB peak RSS. This remains a Count
benchmark under shared load.

The new registry sample changed a private comparison for equal names
from zero to one. Its only use is a negative test inside the lower-bound
search, and equality is decided at the returned position with a separate
length and byte comparison. Hence no behavior changes.

For the 335a4d45 run the phases in README.md ran separately. The
reference used a separate Cargo target to avoid disturbing the linked
build. The app-data and authored-data inputs failed the same way on
stock Rust. The same 13 regular app-data cases passed. The three
Caltrain home inputs, all eight requested optional fixtures and all
seven dependent tests passed. No claim covers the remaining ignored
tests. The npm gate exceeded 60 seconds twice. All four separate commands
passed. See oracle/failures/gate-335a.txt, gate-335a-retry.txt and
oracle/gate-parts.txt.

The integration runner starts the four targets containing the mechanism
matrix alongside the other batches. Each test executable uses one test
thread. The two invocations have separate logs and serialize the stage
report. Some browser and dimension tests start a second filtered runner.
Only the outer final summary per executable counts. Each test filter,
export and dependent result has its own row. Adding the filters to the
library and target totals would count overlapping cases twice.


The completed integration ran all 86 Cargo integration targets, the
library and doc test. The mechanism matrix passed for 73 mechanisms
and 2,628 pairs. Its batch failed seven other tests in mode_pins.
The final counts in REPORT.md exclude duplicate filters, nested runners
and separate exports. The 52 failures keep the integrated check red.
The reference comparison is limited to the three failures in scope.


## Resource input spans and the independent review

On compiler 3214567e the data adapter borrows a vector of argument code
ranges and a table of page names, query expressions and next expressions.
For each resource, web_active_resource_inputs walks argument, gate and
each ranges, then appends the first matching page pair. The function is
copied unchanged from active/walk.lsrk. The Rust version is retained in
oracle/rows.rs solely to harvest the original inputs. A separate Rust
iterator checks the K spans on a million generated inputs. A short buffer
and an out-of-range span exercise the capacity and descriptor errors.

The current join adds the active declaration to the 863 in the review.
Both targets certify 2,908 sites and retain 1,626 checks. The archive from
a Git export without RUST_TREE had the same SHA-256 as the integration
archive. All 219 replay cases passed on all four arms in that export.
The seven-pair Count baseline now gives 16.79 ms Rust and 66.56 ms K
with 30,788 KiB peak process RSS on both sides. See baseline.json.

I used a disposable clang driver to read the compiler's C input and
return a nonzero exit for a native lld link on the unchanged Count test.
The compiler returned an invalidated entry, zero passes, zero failures
and one entry error. The runner exited 2 and recorded a build error.
An earlier driver closed the pipe before reading and hit a broken pipe.
The runner classified that as a build error too. Neither trial enters
the mutation totals. The Linux tests exercise the driver arguments and
the handling of a link failure. The reviewer's macOS SDK is unavailable.


## Published web interfaces on 3214567e

The file map consumes the old destination and the incoming entries in
that order. An entry with the same path replaces the old content. The
adapter lends input rows in insertion order, before any deduplication.
This matters for repeated keys and non-ASCII paths. The differential
compares one million generated pairs with Rust BTreeMap insertion and
append, including empty content and arbitrary bytes.

The evaluator JSON reader handles named and positional structures. It
consumes every event in each additional field, including nested fields,
before reading the next key. Duplicate known fields and wrong sequence
lengths are errors. The public serde error text and compatibility outside
base's bounds remain with the Rust decoder.

The diagnostic owner's public operations build both types of reports.
They cover the skipped warning, the input refusal with a static host
fact, the compiler message and optional range, and all three evaluator
fixes. The generated comparison materializes both sides as exact_diag
records and checks all fields for a million examples per builder. The
ordinary comparison uses the original Rust evaluator diagnostic body
with the range supplied as an input in place of a live provenance map.
The TypeScript comparison uses the original SKIPPED and INPUT constants
and the unmodified web refusal function. Both comparisons use the actual
adapter to turn K's record into the public Rust shape.

The first bridge used the full diagnostic dispatcher with nested JSON
and a special join step to avoid duplicate base exports. The shared
Diagnostic module from aa4e82d684 removes both requirements. The lead
join stages the provider through vendor/diag/web_diag.lsrk. The K code
uses diagnostic_new with diagnostic_none for missing spans. Eighteen
u64 words carry the selected fields across the ABI. The high word of a
span is the offset and the low word is the size. Offset 0xffffffff
distinguishes an absent field from an empty string. Four u64 coordinates
preserve the Rust range. A command contains little-endian u32 lengths
followed by argument bytes. A short pool or descriptor returns -1
without committing the fields. The tests include the 202-byte minimum
for one evaluator refusal, a 201-byte pool and a 17-word descriptor.
The common record carries positions. types_check.lsrk computes them
from the checker's one-based byte coordinates and UTF-8 source.

The typed build still has 887 unique declarations at the root. On
native64 and wasm32 Lean approved 2,996 sites with 1,655 remaining
runtime checks per target. The first bridge had 2,956 approved and
1,677 remaining. The Node replay artifact went from 664,494 bytes to
549,586 bytes. The Rust-free Git export reproduced the native archive
and all 224 results. On seven pairs of the Count benchmark the medians
were 15.10 ms Rust and 62.90 ms K with both high-water marks at 31,392
KiB. These times vary under shared machine load.

The initial bridge run reached all 86 integration targets, library
and doc tests. The 1,032 passes, 52 failures and 250 ignored cases
exclude repeated filters, optional reruns and the dependent. The set
of failing names matched the previous recorded run. Untouched Rust
reproduced the same missing esbuild diagnostic and the two authored
failures, including the exact observed snapshot. The archive for that
run began 4f40be82. Its results are separate from those of the typed
build, which begins b6221899.

The typed build exercised all 86 targets, including the full mechanism
matrix, and the library and doc tests. The totals were 1,033 passes, 51
failures and 250 ignored. Browser, authored and evaluator fixture filters
passed 3, 1 and 4 cases respectively. All 12 publication names traced K
calls and all seven tests in the dependent passed. The exact observed
snapshot and esbuild errors again matched stock. The sole change in
failing names was a pass for the deep drawing refusal in caltrain-home.
That test checks a one-second threshold in drawing_regressions.rs at
line 843. The earlier run took 8.71 seconds for the failing input.
A timing change under shared load cannot establish a correctness fix.
The full run used byte-identical copies of the four test sources in
scope. The archive hashes matched for replay, comparison and integration.
The collector failed on the five invalid range edits and integration.

## Second review of the evaluator and dispatcher

The base pull parser bounds the stack needed for materialized JSON.
Serde's IgnoredAny path only needs to find the end of a syntactically
valid value. Its object keys and string values use the same skip path.
It checks hex syntax even for an unpaired surrogate but never needs the
scalar. Likewise a number requires digits after a decimal point or
exponent but needs no finite floating-point representation. Calling the
normal base reader in this position introduced three mismatches at once.

The K reader now keeps one expected closing delimiter per level. Once
the key is known to be unrecognized, its scratch bytes become the stack.
The parser can resume from the returned position with the outer object
still open. A colon or a comma never permits an immediate closing
delimiter. Top-level keys still use Unicode decoding. The adapter's
error path requires a Rust error to print, so an overzealous refusal
cannot silently hand valid parsing back to Rust. The original reader
failed 20 of the initial replay cases, including an invalid raw byte in
a nested key. The 100,000-deep example uses the native binding to avoid
building a very large local array for every K test arm.

The original resource-row comparison used a stand-in for quoted names.
The current comparison extracts quote, escape_inline_script and the
row format from the pinned tree. It fixes the gate result and varies
the name through both emitted fields. The fixture includes U+2028 and
U+2029 separately from the seeded million. The generated comparisons
also run on edits that survive the replay stage. Each such invocation
rebuilds the edited join, including its generated Rust binding.

Five earlier proposed K edits were invalid range operators. The
historical errors remain attached to the original run. Separate tests
drop iteration zero at the same five loops. The entry mutation exposed
an unchecked first write index in the tests. The smallest example has
one source, no mutations in the plan and one invalid mutation index.
It must leave with status 5. The new sweep records both the original
text and executable replacement for any proposed inclusive range.
