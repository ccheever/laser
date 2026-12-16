# Test262 port observations

## Path selection

The first operation borrows a UTF-8 path for one call and neither
allocates nor holds a filesystem handle. The Rust sample exercises both
the positive paths and fixture exclusions. The explicit cases cover
staging, suffix and prefix boundaries. Rust str arguments provide the
UTF-8 guarantee at this boundary. Lean leaves a runtime bounds check
on the staging comparison. No error is represented as an empty path.
The selector alone says nothing about ledger equality or VM execution.

## Dependencies

The exact-js-test262 manifest is independent of the parent workspace.
It uses Oxc for syntax and static reference information, ibex3 to
compile, verify and evaluate, and plan and js/value for the public
engine traits. None of those operations can be credited to a runner
that only invokes them. No reviewer was requested under the lane fence.

## Metadata

Base 007 text.lsrk supplies Unicode decoding and whitespace. Returning
triples avoids borrowed record fields. A short workspace asks for retry
and the caller ignores all unpublished rows. K formats metadata errors and requests storage. It packs retained
text into a second loan with exact sizes and rebased offsets. The
adapter projects that output into Rust vectors. The Rust oracle compares full
metadata on generated strings and on every readable fixture. The three
build replay uses smaller cases with exact byte comparisons. Concurrent
development runs once used different ABIs in a shared scratch tree
(E0425 missing t262_parse and t262_opens_strict). Give each invocation
a separate overlay and regenerate its bindings.

The nine pairs in oracle/baseline.txt cover 500 scans of all 536 paths.
Medians are 4.81 ms Rust and 52.16 ms K with one ABI crossing per path.
Repeat Rust ranges from 1.77 to 63.75 ms. Peak combined process RSS was
2,670,592 bytes. Heavy scheduling noise and combined RSS prevent an
isolated memory or speed conclusion. Keep Rust in production.

## Judging a run

K now carries the run mask, early error ownership boundary, harness
marker and async failure priority, builtin call cutoff, exact failure
text and first nonpassing state. The real sample includes a refused
builtin during harness loading. Keeping both the log and byte offset
lets the judge distinguish this from the same call in a test. A matrix
of 528 observations compares the complete State with Rust. The replay
selects 249 of these across three builds. The Rust overlay retains
engine calls, profile scans, assembled program storage and file reads.
The first attempt to build the matrix omitted judgments.rs from the
scratch example. Adding the helper to the copy fixed the build.

## Suite

SHA-256 and lower-case hex come from unchanged base 007 digest and
codec modules. The join expands tabs to two spaces because the compiler
rejects mixed indentation at the file boundary. The two pin tests run
through K hashing and equality on actual changed trees. The adapter
still walks and sorts those trees and follows Git references. One
million generated path/specifier pairs and sample-filter lines compare
against Rust. The first development harness used an invalid Rust range
arm (0..=>). Spacing the arrow fixed the compilation error. An early
mutation driver had a NameError on focus before any test executed.

## Reporting

K sorts indices with an in-place heap before hashing passing names.
Empty sets, duplicates, dangling quotes, 140 scalar truncation and
all seven states have Rust answers. Table rounding inspects binary64
bits to avoid rounding twice at half tenths. Rust still owns BTreeMap
entries and their lifetimes, outer loops and the actual sort calling
the K rank comparator. K merges the seven columns and finds the area. The native comparison
checks both tables and ledger differences as a stream grows to 512
items. All four unmodified integration binaries pass. The initial
as_f64 spelling failed LSR0102, so the code widens high and low u32
words separately before adding.

## Worker messages and metadata diagnostics

K owns tab framing, payload flattening, wrong-worker refusal, Unicode
debug escaping, metadata error bytes, command choice and the worker
action after receive. K parses options and advances a cursor under a
host mutex. Rust still owns the child, pipes, timeout and report driver. The committed Unicode range boundaries
are regenerated from the pinned rustc Debug implementation over every
scalar and checked before native comparison. The replay tests were
also executed in Node on a freestanding Wasm build. Generated bindings
are the only module that allows unsafe code in the scratch library.

## Engine

Both profiles come from K at runtime, including all 44 ES2024 exclusions.
The Rust projection holds immutable text and static slices because the
trait demands static lifetimes. K selects ESM versus JSON, graph membership,
refusal category, limit precedence and unit order. The Rust host still
contains real code for Oxc, ibex compilation, module graph storage, JS
values, promise probes and exception introspection. These are partial rows.
The existing Exact3 js/ibex carrier does not implement Oxc or ibex-vm.
The runtime selects the result shape with js/value constants and checks
the returned log tag with the plan scalar helper. The caller loans the
actual foreign value and supplies its text. No graph ownership transfers.

## Engine requests and CLI entry

The K program builder decides which harness file comes next, which
directive and marker to emit, and where the test starts. The realm
state machine requests the run, optional image round trips, task, log
and failure handling in order. The generated bindings pass slices and
scalar tags, so shared record imports do not improve this boundary.
K decides the engine and command. Two Rust main functions forward to
the same adapter. These tests retain the full Rust engine.

## Integrated comparison and evidence limits

[Observed] The independent Cargo package excludes doctests and unit
targets. Its four integration files contain 41 cases. The test bodies
and their bundled sample remain unchanged. The native overlays compare
the list of passing cases, 482 records per engine, ledger bytes and
printed reports with elapsed seconds removed. The probe build runs each
test separately with entry tracing and separately tries targeted default
returns. A trace proves entry, while a failed negative control also
shows that the chosen result mattered. Neither demonstrates complete
ownership. The runner still invokes Rust during execution. No other
package in the pinned tree depends on it.

The earlier three-build replay contained 365 Rust-derived tests, 26 groups for
611 selection paths and 27 private cases. These are focused vectors.
The 41 real integration cases run natively. Oxc and ibex3 do not run
in Pilot or WebAssembly. The generated native workload compares one
million inputs per selection, metadata, strict directive, resolution,
flagged text and worker protocol operation. The driver also checks all
256 one-byte UTF-8 inputs. There is no replay of the full upstream
Test262 checkout. Process spawn failure, timeout and cancellation lack
full differential traces. The K tests exercise the response actions.

The runner uses unchanged base snapshot 007 text, codec, digest,
fields and number. The latter two satisfy the JS store dependency.
The plan types and scalar helpers and js/value types and store come
from the adjacent ports. Only the needed files were copied. Their
definitions share the joined module. The number file imports fields,
so the join consumes that exact import after including fields. An
initial plain concatenation reported `K line 351: imports require a
native K project or a script entry`. Local helpers in bytes cover byte
and delimiter scans, whitespace spans, Debug escaping, decimal output
and short writes. The committed Unicode boundaries derive from rustc.
Cargo still builds the reference dependencies. K uses base SHA-256
for the ported content and ledger digests.

## Mutation results

[Observed] The two TSV logs in oracle record development checkpoints.
The first has 119 sampled edits across all implementation files and
90 immediate refusals. The Unicode data file had zero candidate edits.
Of the 29 survivors, 26 are now exercised by copying the modified
function and its transitive callers on the path to a real test. A
further guard became t262_after_comment so its u32 limit can be
tested without a multi-gigabyte input. Two equivalent parser edits
are explained in mutation-survivors.tsv.

The supplementary sweep has 32 sampled edits and 30 refusals. The
other two are equivalent at equality or below the rounding threshold.
An earlier run of the same CLI seeds accepted the short destination
guard. test_wire_short_flat now refuses it. The recorded sweep is the
rerun. For example, set T262_FOCUS to cli and use
`kmutate cli.lsrk --root . --run './check.sh replay' --max 4`
in a disposable copy with the port environment. The seeds span source
revisions. They are neither exhaustive nor a measurement of the final
program's mutation score. The normal check repeats the focused fault
batch and a separate fixture marker change. It requires the mutated
tests to execute and fail.

## Harness failures and corrections

[Observed] Cargo test first tried to link the example with no K library
and reported `error: linking with cc failed: exit status: 1`. The example
and reference now have separate scratch trees. The first CLI comparison
then got `FileNotFoundError: [Errno 2] No such file or directory` for
tests/sample/ledger-ibex3-es2024.txt. The binary still contained the
previous scratch root. Changing copied file times alone failed again.
The check cleans this package's release targets between overlays.
The first tracing assertion, `assert sorted(reached)==cases`, failed
because two suites define seeded_profile_that_counts_refused_calls_is_refused.
The collector now keys results by both suite and name and compares the
full multiset. The original uninstrumented test count was correct.

[Inferred] A persistent K store across host completions and a common
interface for borrowed VM roots are the largest remaining ownership
changes. An exported Fn parameter is rejected with LSR0105. An exported
Arena receives a C declaration and no Rust binding and fails Wasm
lowering. Caller-provided slices work for retained metadata and
transient rows. The current integration leaves the public maps, process
state and VM roots in Rust. No timing conclusion about a full K runner
is possible from the selector workload.

## Verification before Update 7 work

[Observed] The pre-steer run used Laser 3214567e49a7
and rustc 1.100.1. Lean approved 975 of 1,478 CheckIr sites. The other
503 retain checks. Optimized native, the forced-check sanitizer build,
Pilot and the separate Node WebAssembly invocation passed 418 tests
each. All 43 targeted K faults and the fixture edit were refused.
All 41 native test cases passed on each implementation. Each case
entered 1 to 39 distinct K bindings in the separate trace build.
The 32 targeted bypasses each failed their selected test. The sample
record counts were 482 for ibex3 and 482 for ibex3-es2024 in both
builds. The mixed implementation retains the ownership gaps listed in
the README and has no rung 3 claim.

## Update 7 baseline and engine

[Observed] Fetch and merge were already current. Before edits the entire
check reproduced evidence.json byte for byte with compiler 3214567e.
The 856-line ibex3 row is the first file revisited. The HashSet,
served list and two Option<String> fields have been replaced by K's
sorted unique index, an append-only byte loan and two first-error spans.
Rows have a numeric format mask. Adding the same id with both formats
retains JSON recognition. K checks both capacities before insertion.
The host only supplies initialized storage on request. The profile
no longer caches vectors or splits returned strings at runtime. Its
static Rust references are a literal projection of the K constants.
K owns the host script, queued diagnostic text and print delimiters.
The VM, Oxc, the actual callback calls and object lifetimes remain
foreign. The row stays partial.

[Observed] The focused check exercised 20 K tests, 4,096 generated
cases and all 14 unmodified realm tests. The generated comparisons now
include the Engine::thrown result for marked and unmarked payloads.
A first K test used the reserved name out and failed LSR0002. Renaming
the scratch array payload fixed it. A seeded capacity mutation accepted
a strictly larger loan only. A new exact-fit test refuses it.

## Run file

[Observed] K now scans profile rows in prefix and declaration order,
fills the run schedule and consumes harness read completions. A failed
capacity check leaves both the byte loan and interval table untouched.
Context diagnostics use a K renderer. The focused run passed 255 K cases,
4,096 generated cases per operation and the 14 rules tests. The foreign
scope walk and actual trait calls are still in the integration.

## CLI feature report

[Observed] The host lends the path bytes and a row per feature
occurrence. K groups the ordered rows, accumulates their three counters,
keeps a stable top forty and renders the escaped reason and feature
rows. The BTreeMap and sorting closures have left the CLI adapter.
The native oracle also checks 0, 1, 39, 40, 41 and 91 groups with
ties, duplicates and non-ASCII labels. The focus run passed 21 K tests,
4,096 generated cases per operation and 14 rules tests. An initial
binding called fail was reserved. The column now uses misses.

## Suite file

[Observed] K interprets the fixed manifest fields, normalizes the path
separator, sorts the listing by path, size and hash, sorts neighboring
fixtures, and owns a LIFO stack with retained name bytes and exclusive
ends. Successful reads append exactly once. The adapter supplies storage
and retains the source strings returned by the filesystem until requested.
The K tests cover exhaustion and both row and byte capacity refusals.
The focus run passed 80 K tests, both pin tests, 14 rules tests and
4,096 generated cases per operation. The Rust filesystem driver still
walks OsString paths and executes the Git fallback reads.

## Realm interface

[Observed] K now decodes the two exports, renders the refusal code and
message, and compares live allocation identities. The adapter borrows
host addresses without dereferencing them in K. A differential calls the
original Realm::start_call with generated names, checking both known
exports, repetitions, unknowns, controls and Unicode, plus closed load,
detach and snapshot refusals. The focused run passed six K tests, 4,096
generated cases per operation and all 14 realm tests. The foreign value
and Arc lifetime, user-defined Host and JsRealm bodies are still Rust.

## Totals and ledger

[Observed] K owns normalized ledger fields, duplicate replacement,
directory matching, ranking, row output and arithmetic. The checked
profile validates a row increment after the passing name becomes
visible. Two cargo rustc examples compile the original totals module
and its replacement together, with overflow checks and debug assertions
set oppositely. Both passed five scenarios including caught panics.
The release overlays explicitly set the package overflow mode, as does
the K binding. Table tests include wrapped totals, including percentages
above the range of u64. The inputs are integers and the result is text.
There is no public floating parameter here.

[Observed] The first edit inserted a generated ledger comparison outside
its loop (E0425 on i, stock and replay). Moving it into the generated
loop restored the build. Focus passed 25 report cases, 4,096 generated
comparisons and the 14 rules tests. Three additional assertions in a
single test then refused the zero digit, digest tag and percentage
mutations that survived the first sweep. The fourth survivor cannot
execute with a 32-byte digest output. See both receipts and
mutation-survivors.tsv. Public mutable BTreeMaps remain in Rust.

## Engine contract

[Observed] K selects the continuation, whether the VM must be polled,
the export, the image comparison and diagnostics. K resolves refused
global identifiers against the active Profile. The host still gets
scope observations from Oxc and invokes arbitrary Engine bodies.
Four new vectors use the original engine's profile and original
refused_call on whole programs. Focus passed four K tests before the
added vectors, 4,096 generated cases and 14 realm tests. The first
short-buffer test used take on an edit loan, which returns a read
slice (LSR0105 and LSR1003). A dedicated six-byte buffer fixes it.
The first sweep missed the panic suffix. A non-refusal case now
exercises it, and the repeat refused all five mutations.

## Process boundaries

[Observed] The ibex3 binary now forwards directly to its named K entry.
K returns the profile and command, usage bytes, error prefix and exit
code. Focus passed 22 wire tests, 4,096 generated comparisons and the
14 rules cases. In addition to sample runs, the integration gate now
compares both engines' usage failures on six invalid invocations.

[Observed] The ES2024 binary now forwards through a named K entry as
well. Its focused run passed the same wire tests, reduced generated
comparison and rules suite. All five sampled main mutations failed.
The two Rust start functions remain forwarding adapters.

## Metadata across binding-sized pages

[Observed] stream.lsrk owns a u64 cursor, list and negative state,
comment and quote handling and multi-page diagnostics. The adapter
loans at most 1 MiB plus 16 lookahead bytes. It follows the cursor
when the reader rewinds to the start of a terminated block. A Rust
String is only constructed from the span of a complete item. Long
flag comparisons use the same page bound. Forced widths 1 through
17, the generated text and public calls with fields exceeding 1 MiB
exercise that path. No 4 GiB allocation was attempted.

[Observed] A raw eq_at on a short suffix triggered BoundsTrap. The
length guard in t262_at fixed it. The factored flag helper initially
iterated &&[String] (E0277). Iterating the supplied slice fixed that.
A dedicated strict-directive vector killed the remaining stream fault.
Focused tests passed 23 K cases, 4,096 comparisons per operation,
the wide fixtures and all 14 rules cases.

## Final evidence after the steering update

The full pre-edit run agreed with the preceding evidence at 9926b00404.
The final run on the same compiler has 1,226 approved CheckIr sites and
661 residual checks. The 441 tests comprise 269 engine and judgment
vectors, 100 other Rust vectors, 46 private tests and 26 batches of
611 paths. All 441 passed on each of optimized native, sanitizer, Pilot
and Node Wasm. All 44 targeted mutations and the separate fixture
marker failed. Refer to evidence.json for commands and the operation
list. Each of 17 generated comparisons ran one million iterations.
The integer percentage operands are compared by Rust's rendered text.
No new input parameter is a float.

The original and mixed builds each passed all 41 unmodified cases.
The two engine processes each matched 482 records, ledger contents,
normalized console output and six usage failures. Native tracing saw
1 through 57 distinct K bindings per case. All 32 targeted default
returns failed. Discarding a successful ABI result and returning a
contract error instead failed a witness test for each of 74 distinct
bindings seen by the integration tests.

The installed adapter inventory also drives 99 separate Cargo build
controls. They restore 72 old bodies, adding an ignored K call in the
library variants, and disable 27 adapter-only helpers. All 99 fail the
build script's source integrity check. This check rejects a replacement
before type checking, including code whose old imports no longer
exist. It establishes which bytes the tested build accepts. It cannot
establish behavioral dependence for methods outside the runtime traces.

The changed-source sweep receipts in oracle/sweeps retain the pin,
source, joined dependencies, tests, vectors, runner and vendor hashes
for each historical input. The last sample per edited module totals
55 edits, 53 refused and two equivalent edits explained in
mutation-survivors.tsv. The shared record declarations had no candidate
edits. Initial totals, lib and stream samples are kept separately.
The unmodified sources retain their old receipts in
oracle/previous-sweeps.jsonl. No result is extrapolated to a different
input hash.

Only lib.rs rises from rung 1 to rung 2. In particular the engine's
refused globals now match the original Rust profile on captured Oxc
scope observations. The three-build replay includes shadowed and
unlisted names, and a reversed global guard is caught by a seeded
fault. Callback ownership remains open. See README and coverage.csv
for each remaining Rust responsibility. The runner still requires
the actual JS compiler and VM, and a real dependent is absent.

## Independent audit

The reviewer confirmed the metadata row with one missing boundary test.
See AUDIT-RESPONSE.md for the reproducer, focused replay, control builds
and sampled mutations. The first version of the page test harness used
a variable loop bound and the Wasm compiler reported a Lean cutpoint
failure in t262_check_pages. A fixed 2,048-step limit for the short
committed examples and an explicit fuel facet resolved that check.
This bound belongs only to the fixture driver. The production cursor
does not use it. The first sweep launch used a file outside the named
copy and kmutate refused it. The corrected command passes the file
inside the copied root.

## Publishing worker results

The old parent held Vec<Option<State>>. The new parent keeps a mutex
over a loan of generated T262Answer records and one byte buffer per
job. K claims job numbers, classifies the reply, requests kill or wait
and commits a row at its original index. A disconnect holds state 8
until the wait result arrives. A capacity retry preserves the pending
state. K checks completion after the threads join. Rust projects the
bytes at the K-supplied split into the public State enum. The host still
owns the pipes, clock, child handles, synchronization and memory lifetime.
The CLI row stays partial, including single-loan message and row limits.

The check compares publication to Rust read_reply on generated text
and 15 committed replies. The worker probe runs the original public
run_workers function and its adapted version with one and two child
processes, then checks a deliberate timeout. It compares ordered return
values, including the crash diagnostic. This is evidence for observable
results. It does not inspect the exact OS kill and reap sequence.
The stock integration tests leave this driver uncalled. Two additional
runtime omissions use the probe as their witness.

A record-slice prefix for the empty test produced LSR0107 unknown
method take and LSR1003 aliasing conflicts. The real driver probe now
calls run_workers on an empty list. The receipt gate also caught a
trailing blank line appended to test_bytes_utf8_tail while adding a
worker test. Restoring the original test bytes preserved its receipt.
The first worker sweep exposed a missing field boundary for Failed
replies. The new vector and a corresponding fault now guard it.

The final clean archive check approved 1,248 of 1,912 Lean sites.
The 489 tests per backend comprise 269 engine tests, 140 other
harvested cases, 54 private tests and 26 path batches. The generated
comparison now includes worker publication as its eighteenth operation.
The worker probe agreed with Rust and caught both additional runtime
omissions. The source gate covers 101 changes, including the two new
helpers. The final checks and sweep limits are in AUDIT-RESPONSE.md.
