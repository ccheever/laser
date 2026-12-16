# SVG parsing experiments

The first vectors replay the seven inline sniff inputs plus malformed,
seeded and 4096-byte boundary cases. The early direct eq_at version failed
46 of 53 tests, including empty input. A guarded prefix comparison fixes
the trap. Snapshot 002 supplies base_scalar, base_validate and base_find.
The baseline compares alternating batches of the same XML header
probe on optimized Rust and K and reports process RSS including the driver.

## XML and sizing

The open stack is threaded through the start events. Raw names remain in
the validated source. Attribute and body text use a second contiguous
UTF-8 buffer since references cannot expand. Reusing the output as the
stack makes a failed call cheap to discard. The first implementation of
the loop over six-word rows failed Lean on the quotient bound. A local
count works. Fixed-width shared records alone cannot remove the join,
since num returns records and Wasm requires one module.

The 53 XML vectors compare every event, line, field, error and both flags.
The 32 sizing vectors check presence and float bits. Six large style
fixtures and the uncapped seed run via the unmodified Rust tests. A small
private budget exercises overrun and retry under Pilot. The K exact-num
files are unchanged. The native adapter borrows XML only for the call and
allocates Rust Strings when exposing the result. It doubles the rows and
retries on insufficient capacity.

## Stylesheets

Twenty-four sheet queries add raw matching order, dropped selectors,
winners, remaining work and remaining applied bytes. All 163 K checks
across the port passed under laser test and Node, and 14 mutations
failed. Private budget fixtures run via the original Cargo tests.
The first Wasm replay failed Lean at svg_css_case. Splitting inspection
of drops, hits and picks into separate functions resolved the failure.
The CSS code uses snapshot 002 table and order for interning, winner
positions and the stable specificity sort. The committed alphanumeric
transition table comes from enumerating Rust char::is_alphanumeric.
Shared blocks are ranges in a flat declaration vector. The prototype scanned
all rules before indexing candidates by bucket. Class membership
was linear. This cost more on large unmatched sheets. On work
exhaustion during candidate selection a different visitation order could
leave different unused credit. The public error remained the same.

## Presentation values

The strings, comments, escapes, comma parsing and identifier subset used
by values.rs run in K. The generic name mapping is a local stand-in for
kernel/style/theme/typeface. The 31 font vectors include escaped numbers,
unterminated quotes, generic names and malformed lists. The 37 presentation
vectors include relative-weight boundaries and numeric formatting. All 231
K checks passed on all three arms and Wasm, with 19 rejected mutations.
There is no general CSS token stream API or proof of equivalence for
arbitrary mixtures of escapes and non-ASCII input. The public integration
suite exercises a small fraction of the family grammar.

## Index and full document comparison

Replaced the linear prototype with an index over distinct selector keys.
The matcher visits tag, id and each unique class in input order. Hits
sort on specificity and original position. A reversed insertion order
preserves the candidate order of each bucket. Twenty-two Rust traces
capture the unused credit on either side of work refusal. Varying the
credit mattered. When a mutant stopped after tag candidates, credit 1
gave the same refusal and credit 2 exposed the bug.

The first native dump comparison failed at byte 107889, line 19. Updating
an existing name changed its slot position, losing an unrelated id on a
third assignment. Query before inserting into base_map_bytes and update
only the pointed-to value. The private merge regression mutates that lookup.
When adding fixtures moved four mutation targets, their designated tests
no longer rejected the mutations. They now follow the XML input itself.
The corrected comparison includes the formatted error and islands result.
All 88 dumps agreed over 72,845,161 bytes. The 327 K tests and Wasm
exports passed, all 44 mutations failed, and both Cargo suites passed.

## Dependencies at the first integration

The first integrated build used base snapshot 003, including radix for hexadecimal
digits, number for signed integers, text for scalar and substring work,
table for interned names, and order for hit sorting. Selector hashes
compare keys in different buffers, so they need their own probe.
These files and the selected exact-num sources are copied unchanged.
Updated num/utf8 now uses base_validate. The fixed-width native record
update cannot eliminate the join. NumDecimal crosses helper boundaries
as a return value, and Wasm still needs one module. The join resolves
the import in base/number by placing base/fields before it.

The available kernel/style words and frozen types are vendored unchanged.
The build uses ks_word, ks_space and ks_trim_start. The local schema
lookup contains names, prop kinds and wire ids from the pinned
kernel/tables/schema.json. The family_members stand-in classifies the
first decoded token, including an escaped comma or space. Both are
replacement candidates when the provider publishes those functions.
The Rust bridge still needs the provider's actual StyleProps for
set_dynamic, FontWeight mask observations and filter inspection.
Testing the bridge measures this dependency in Rust. It does not show
that a full kernel style implementation runs in K or Wasm.

## Evidence limits

Tree vectors compare ids, types, children, text presence and attachment.
The native document comparison adds dynamic row contents, warnings,
fonts, metadata, formatted errors and island results. The giant
amplification fixtures run natively through Cargo. Private replay tests
cover short loans, hash updates, command order and numeric retries.
Finite cases cannot establish equivalence for every CSS spelling, XML
name or kernel row. Large allocations and traps discard unpublished
results. A hostile input pushing a buffer beyond the u32 representation
is outside this ABI. Fuzzing and per-arm peak-memory isolation remain
open. No independent review is claimed.

## Pre-update run

The last step moved patch publication and writes to the per-node weight
array into K. A refused setter can trigger one numeric retry. An empty
patch leaves the inherited weight intact. The small transactional sheet
test checks storage refusal and four caps before retrying. Eighteen more
mutations cover XML failures. The final 321 Rust vectors and seven K
checks all passed on three arms and Wasm. All 68 edited tests failed.
Lean approved 1,420 sites and left 926 residual. The native adapter
again matched all 88 results and passed 30 SVG and 205 contract-lower
tests. These figures supersede the intermediate runs above.

The previous eight 100,000-call SVG header batches took
42.30–44.75 ms in optimized K with bindings and 10.74–12.18 ms in
optimized Rust. The paired process peaked at 2,452 KiB RSS on Linux.
The header was already in memory. The workload excludes file access,
full XML parsing and style resolution. The slowdown is a regression.

## Compiler update 2

The joined sources passed the declaration and duplicate-name checks.
The silent-result audit found no unguarded eq_at, missing target,
arena use, Slice[i64] or unbound arithmetic f32 literal. Scalar
conversions remain explicit. All replay storage is bounded. The tree
tests have the largest fixed scratch and exercise the Wasm build.
The source join still resolves dependencies for Wasm. All vendored
files matched the merged provider files. Snapshot 005 replaces the
local selector table. The two base predicates agree with Rust 1.100.1
over all 1,112,064 Unicode scalars.

The sample in oracle/km has 406 edits. The initial runs refused 315,
accepted 86 and timed out on five. Timeouts count as unresolved until
replayed. Ten accepted edits have no observable effect on valid inputs
as detailed in mutation-survivors.tsv. The tests now check the other
76 and all five timeouts. Some edits correspond to several identical
operators in a line. Test each position. The XML and sniff changes
are in mutations.py and regressions.py reads the other changed lines
from the raw logs. Moving the shared text-run loop made its advancement
testable in isolation. Testing the returned status alone missed a
stale inline read followed by a storage refusal. A spare pair of
offsets now exposes that write. A malformed quoted font needed a
terminal newline so a later syntax error could not mask the edit.

The public parser comparison compiles a scratch Cargo example from the
original module files and an appended driver. The dependency package
is the adapted library. The generator seed is 0x7bafa90116d1e308.
It varies tag bytes, nesting, names, prefixes, units, delimiters, line
breaks, stylesheet limits, malformed entities and attribute values.
It mutates byte prefixes independently of the UTF-8 input to the string
APIs. Debug output includes all document fields and typed operation
payloads. Natural size compares float bits. This is native evidence
for the port with the real Rust kernel-style dependency. The generator
does not exhaust the grammar or replace the compact Wasm vectors.

The updated sample uses the same in-memory 100,000-header probe. In
eight batches, K with bindings took 225.38–337.25 ms and Rust took
37.95–77.69 ms. Shared process peak RSS was 2,420 KiB. Concurrent
builds on the host made both arms slower than the previous samples.
The measurement still shows a regression relative to Rust.

The revised vectors total 368, with 22 private tests. All 390 passed
on optimized native, sanitizer, Pilot and Wasm. Lean approved 1,430
sites with 927 residual. The named negative batches rejected 76 and
92 changes. All 88 document dumps matched over 72,845,161 bytes,
and all 30 SVG and 205 contract-lower tests passed with K. The
seeded comparison matched on one million cases. All ten public
adapter probes passed with both implementations and failed when
their respective methods returned before calling K.

Extracting svg_text_run changed the population of possible edits.
A second lower.lsrk sample in oracle/km/after rejected 35/40 with
no timeout. Two existing tests gained assertions for the fallback
tag diagnostic, every conditional type, mask presence and the first
eligible element id. The same 40 edits in oracle/km/final were all
rejected. The original 406-edit sample is unchanged.

The preceding build on the same K reported 1,429 approved and
928 residual sites. Both runs covered 2,357 sites and passed the
gate. The counts above are from the committed combined run. The
positive and follow-up batches were also repeated after the final
tree assertions, giving 390 native and Wasm passes and 92 failures
of the intended edits.

## Compiler update 3

Both native and Wasm builds succeeded with RUST_TREE unset in a
git archive of the checked-in source. The clean check verifies the
committed vectors against fresh answers and writes its artifacts in
scratch. The harness keeps the single source join so the same families
can be replayed in the copies kmutate creates. Update 3 supports
multi-file Wasm and native record arguments.

The latest mutation sample rejected 396/406. The ten survivors match
the ten equivalence explanations by file, line and both tokens. An
initial timeout occurred on XML line 194 when the text cursor stopped.
Running the existing single-step probe first refused that mutation.
See oracle/km/update3/before and oracle/km/update3. No timeout is
counted as a refusal. A separate development Wasm trace entered all
104 locally implemented functions. Optimized code inlines some helpers
so counting entries on that build alone underreports coverage.

The updated sniff sample in oracle/bench.txt spans 151.48–184.88 ms
for K with bindings and 32.23–54.21 ms for Rust. The benchmark child's
peak RSS was 9,984 KiB. This getrusage observation can include initial
process launch overhead. The earlier Linux samples read process status
from inside the running program and are not directly comparable.
The macOS conversion of bytes to KiB was not exercised on this host.

On compiler 2f0700f0 the full archive check passed all 390 cases on
each arm and Wasm, rejected 76 and 92 named edits, and matched the
88 document fingerprints. Lean approved 1,430 sites with 927 residual
checks. All 30 SVG and 205 contract-lower tests ran through the adapter.
Both Unicode predicates matched on every scalar. The million generated
comparisons passed, including the additional constructed sizes with
NaNs, infinity, signed zeros and a subnormal. Ten early returns broke
all ten adapter probes. The scan buffer test checked both sides of
the representable length including space for a diagnostic. Hashes
and modification times of all 26,586 archived files stayed unchanged.

## Update 5 and two reviews

The first audit's survivors were at class 65 and the second viewBox.
The later reviewer also removed the underscore case. Added seven
stock stylesheet traces and three size traces. The old harness had
never matched 64 distinct classes, so its replay buffer needed room
for the larger index. The test compares work and applied credits as
well as the selectors, declarations and winners. Supplementary native
examples compare the resulting documents, warnings and styles.

The prior width conversion panicked at a private stylesheet limit of
2³². A new small wide_bounds test first passed on the stock implementation
and failed on that conversion. Lending a saturated credit and returning
only the charge preserves the larger caller balance. A second red test
showed that keeping 192 free bytes rejected a representable length of
u32::MAX minus 191. The new reservation saturates and K handles an
unrepresentable error output separately. The capacity tests exercise
the arithmetic without allocating the maximum. The standalone sizing
entry now lends individual pairs. The seen mask stays in K and survives
an unparseable first occurrence.

The first resample after the changes to the natural and XML modules
missed an overflow guard on numeric entities, the final bad viewBox
token, zero-length spans and an invalid scalar subspan. The new probes
refused these edits. In the targeted negative replay the decimal
entity edit trapped while computing 4,294,967,360. The unchanged parser
rejects the reference before reaching that multiplication. The final
sample refused 398 of 406 with zero timeouts. All eight equivalent
changes have individual explanations in mutation-survivors.tsv.
The separate development Wasm probe entered 106 of 106 functions.

The eight paired sniff batches took 47.94–86.34 ms in K with bindings
and 9.95–21.10 ms in Rust. Peak child RSS was 10,752 KiB on Linux.
Snapshot 006 supplies all six base files. The check verifies the
snapshot before joining, including in the K-only build.

The final native and Wasm builds approved 1,431 of 2,364 Lean sites
and kept the other 933 checks. This includes the new per-attribute
validation, checked line traversal and diagnostic-size handling.
The new compiler also changed approvals in the unchanged tree, as the
reviewer recorded. All 378 Rust vectors and 26 private checks passed
on optimized native, sanitizer, Pilot and Wasm builds. The negative
runs rejected 88 primary changes and 92 follow-ups. The 30 SVG and
205 contract-lower tests agreed with the pin, as did 88 document
dumps over 72,845,161 bytes, both predicates on 1,112,064 Unicode
scalars and the million generated inputs. All ten probes failed on
early return. Substitution of all five stock files passed the public
assertions but missed every required native return. No live Rust
reference or tracked file was edited by the checks.

## Compiler Update 7

The unchanged baseline passed all 404 cases and the original Rust and
generated comparisons. Native and Wasm approvals rose from 1,431 to
1,433 of 2,364. The other 931 sites retain runtime checks. Snapshot
007 is byte-identical to the six files in this crate. The version 2
test report now records a status for each selected test. The inputs,
test cases and implementation are unchanged, so the recorded Update 5
mutation sample still applies.

## Audit follow-up on Update 7

The opacity test observes the decimal before it becomes a style patch.
The f64 values of 57 / 100 and 57 * 0.01 differ. Checking only the
published patch allowed the change. The font test checks the converted
zero string against the literal with its unit still present. The two
mutants failed at ordinals 76 and 40 in their respective focused runs.
The new reply probes change a successful ABI output before the caller
reads it, check the exact effect and reject replacement by the stock
answer. A return marker alone cannot establish that dependency.

For large documents the host lends 16 MiB at a time. K retains a
representative byte for each long run of ordinary text and records
the span to reinsert. The host keeps the original buffers alive.
K translates the offsets after XML validation and entity decoding,
then uses two binary searches per published range. This preserves
the ordering of errors and avoids a u32 index over the whole file.
An individual field, the retained XML, row arrays and diagnostic
storage still need to fit their own u32 bounds. The kernel style
provider still constructs StyleProps. All 15 vendor files match
their sources, including the NumAction addition.

The first nested stylesheet probe shrank a 1,048,618 byte document
to 1,078 bytes and returned success instead of status 18. Keeping the
outermost active style depth preserves all charged bytes. The fixed
probe retained all 1,048,618 bytes. Other probes found that XML can
accept a terminator overlapping the opener and that compaction of
the original 4096-byte sniff prefix can move a scalar across the cut.
The reader now preserves that prefix, and K applies the correct
delimiter rule for each entry. Eleven documents exercise every page
size from 16 to 128 bytes. A separate local comparison of paged and
single-buffer XML on 100,000 generated inputs agreed on event payloads,
error text and lines. The committed Rust comparisons cover a sparse
4,294,967,341 byte input and 50,331,694 bytes of mixed text and CDATA.

One sampled change to the binary search loop did not terminate. I
stopped that process and added an empty range as the first search.
A start tag shorter than its six-word row now distinguishes attribute
cursors from text spans. The final uninterrupted samples rejected
160 of 160 edits in the four changed families with no timeouts. The
older samples keep their original compiler revision.

At compiler 3214567e Lean approved 1,528 of 2,484 sites with 956
residual checks. All 382 vectors and 29 private checks passed per
arm and under Wasm. The full comparison matched 1,000,000 generated
cases, both predicates on 1,112,064 scalars, 88 document dumps and
all 30 original and 205 contract-lower tests. The 90 explicit and
92 follow-up faults were refused. Eight 100,000-call sniff batches
on the shared Linux host took 33.34–50.82 ms in K including
bindings and 5.97–12.33 ms in Rust, with peak RSS of 10,752 KiB.
