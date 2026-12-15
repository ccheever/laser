# Reader study

The published crate contains eight unit tests in de/error.rs. The runner
extracts their inputs and the unchanged translate_position body into scratch
and adds three boundaries. The initial helper used snapshot 002 UTF-8 validation.
A column falls back to bytes when a prefix splits a scalar. The first 11
comparisons passed on all three arms with 47 approved and 37 residual sites.
No parser credit follows from this helper. Snapshot 002 number was reserved
for binary64 conversion.

K owns lexical boundaries, decoded string bytes, radix and decimal grammar,
calendar arithmetic, nesting, duplicate detection and published event links.
No Exact3 crate dependency. The initial shared dependencies were snapshot 002 text and number.
The current files use snapshot 007 fields, text and number. Local bt_encode handles escape emission.
The cursor stays private. Cross-file record imports do not help a standalone
Wasm build. Explicit target builds concatenate sources in scratch.

First native replay found 4 of 783 fixtures, 1 of 50 boundaries and 139
of 10,000 mutations different. Examples include accepting an extension
of an array of tables and choosing a duplicate before an invalid scalar.
The next run had 24 of 100,000 mutations different. Matching lexer
recovery and delayed integer conversion left 13 of one million. All 13
were conflicts on arrays of tables whose bodies had errors. Rust commits
those tables only when it sees the next header or EOF. K now defers that
error. Comparison includes key lookup, types, strings, signed and floating
bits, and ordered array elements. Dates retain the original byte range.

## Baseline protocol

piece-ceiling reads one two-row UTF-8 document with a nested array and
selects the first integer ceiling. Rust parses to Value, performs the
lookup and drops it. K reuses private event and decoded-byte loans and
performs two public lookups. Alternate order for thirteen pairs of
10,000 operations and retain all samples. Summarize the final eleven
pairs by medians after two warmups. Count requests and cumulative bytes
in a separate build using a counting Rust allocator. Record the K loan
size separately. This measures a caller-visible query, with different
internal representations. It cannot establish performance parity.

Corpus editing added 26 discrepancies in 100,000. Rust decodes the rest
of an invalid header before testing descent through an existing scalar.
The numeric decoder also diagnoses redundant 0D and uppercase radix
prefixes before interpreting E as an exponent. At one million template
and 500,000 fixture edits, trimming the last incomplete inline token too
far caused three regressions. One further input was accepted by the pin
despite extending an array of tables through a longer dotted path.
Restricting the immediate-parent rule and preserving whitespace in
unfinished quoted tokens resolved these. Seeds remain in cases.rs.
Representative old outputs follow. The lane scratch logs first, second,
third, fourth and fifth hold the development comparisons.

    invalid/array/extend-defined-aot.toml got 65 want Err(-23) duplicate key
    invalid/string/bad-escape-03.toml got -16 want Err(-15) missing escaped value
    invalid/table/append-with-dotted-keys-03.toml got 65 want Err(-16) duplicate key
    invalid/table/newline-04.toml got -6 want Err(-7) missing table open
    edge44 got -5 want Err(-7) string values must be quoted
    corpus492690-invalid/array/extend-defined-aot.toml got -26 want Ok(0)

The original Wasm driver read a one-byte Boolean result as a four-byte
batch counter and reported `{"name":"laser_test_bt_retry","status":0,"code":769}`.
It now checks Boolean tests for byte 1 and document batches for word 0.
The first timing build failed with E0425 on black_box and E0502 borrowing
the benchmark loans. Qualifying the function and sizing the loans before
borrowing fixed the harness. The initial position generator treated an
integer as a string and the first mutation selector hit two source sites.
Both were isolated to scaffolding. The SDK and loan diagnostics are in
the lane BLOCKERS.md.

## Original baseline result

The [first samples](oracle/bench.csv) gave medians of 15,675,542 ns Rust and
6,742,709 ns K per 10,000 lookups including parsing. The paired median
ratio was 0.440. For a 99-byte input the allocator saw 27 requests and
9,663 cumulative bytes from Rust, zero requests from K. The K caller
supplied 960 reusable bytes. Stack frames, peak live bytes and code
loading are unmeasured. The allocator probe observes Rust allocator
calls only. The K no_alloc certification provides separate evidence.
With this small document and a shared host there is no adoption claim.
Sibling lookup scans prior children. Wide tables can take quadratic
time. No hash table or hidden allocation was introduced.

## Audit and revised checks

The independent audit caught an error in choosing *which* conversion
failed first. The existing corpus mostly corrupts single tokens. It rarely
produces two syntactically sound overflows under reverse-sorted keys.
Before changing K, the new boundaries gave 11 mismatches. The smallest
was `edge0 got -3 want Err(-8)`. The K replay reported
`"passed":195,"failed":3`. The cursor now records whether any number
failed conversion. K marks those leaves and chooses the first one during
a traversal after syntax, decoding and table checks. Relinking existing
event rows avoids another caller buffer. The sorted and document-order
APIs share parsing and capacity rules. The assembly still scans earlier
siblings and the ordered mode adds an insertion sort. Both incur
quadratic work on wide tables.

The default mutation sample caught missing tests for a standalone BOM,
a signed malformed float and both ways of accidentally forcing the sorted
mode. The four new runtime seeds each fail one test. The position sample
had no survivors. A hung recovery loop left a native subprocess alive
under an initial driver-only timeout. The runner now bounds and cleans up
the subprocesses it starts. I stopped the preliminary run after integration
and restarted from a clean export with those changes and the additional
vectors. A separate focused check hit the timeout for both loop faults.
During development the new Rust harness tried Spanned::map and got
`E0599: Spanned<...> is not an iterator`. It now uses Spanned::new with
the original span and owned contents.

[The response](AUDIT-RESPONSE.md) maps each finding to its check.
[Evidence](evidence.json) records the latest run. The first audit replay
checked 1,356 documents on four builds, with 20 position checks and
one storage and ordering test. The import test ran separately.
Native comparison checked both modes on 1,500,972 generated and fixture
inputs and 1,260 Rust-tree files. Counts overlap with replay.
These comparisons sample compound errors without proving equivalence
for arbitrary input.

The registry package lists no integration test target. The scratch overlay
uses its original eight unit tests and nine doc examples, plus six tests
from exact-piece-table. Only calls to DeTable::parse and translate_position
go through K. Some tests concern serialization or source counting and never
call the reader. The dependent still owns validation and typed projection.
The adapter must allocate Rust representations to keep those APIs. K owns
the document reader and caller-funded event representation independently.
The coverage rows distinguish this integrated subset from borrowed queries
and unported mutation, conversion and serialization APIs.

The first repository check passed but npm's update notifier contacted its
registry. The npm debug log recorded `http fetch GET 200 https://registry.npmjs.org/npm 212ms`.
This was outside the lane's Cargo-only network allowance. Use
`npm --offline --no-update-notifier run check` for the repository check.

## Rerun on the audit compiler

The [audit samples](oracle/bench-audit.csv) use the same piece-ceiling
protocol and source-order entry point. Medians after warmup were
17,120,333 ns in Rust and 7,445,958 ns in K for 10,000 queries. The paired
median ratio was 0.429. K samples ranged from 6,269,041 to
11,020,917 ns. The allocator results were unchanged. These timings cover a
small lookup, with no estimate for iteration across a large sorted table.

Lean approved 586 sites with 375 residual checks per target. Four TOML
exports certified no_alloc. All 54 named mutations compiled and produced
runtime failures. The overlay passed one additional regression for
conversion ordering alongside the 23 original tests. The full check
passed from a clean export and the committed K replay passed separately
with RUST_TREE unset.

## Table width

Before and after changing the index, I ran the same [width probe](oracle/width.rs)
on compiler 2f0700f0, optimized native on the shared arm64 host. Create
k distinct nine-byte keys in a fixed permutation, then time parsing and
one successful lookup per key separately, three repetitions each.
[Before](oracle/width-before.csv) and [after](oracle/width-after.csv)
include all rounds for both APIs. Median microseconds at 32,000 keys follow.

| Mode | Parse before | Parse after | All lookups before | All lookups after |
|---|---:|---:|---:|---:|
| Source | 1,714,771 | 10,430 | 1,690,729 | 3,435 |
| Sorted | 4,157,926 | 10,824 | 5,892,026 | 3,257 |

The v2 tape pays three additional u32 words per row. AVL search and
insertion bound comparisons independently of hash collisions or input
order. Height h requires at least F(h+2)−1 nodes, so 48 stack entries
suffice for fewer than 2^28 records. The sorted walk visits each child
once. This probe measures width scaling and excludes buffer allocation.
Both modes matched Rust on 1,500,972 documents and 1,260 tree files
after the change. All 213 original replay tests passed at the new stride.

## Document diagnostics

Parsed the seeded corpora with the unmodified pinned Rust crate and
grouped errors by message and span. Structural failures override delayed
decode errors. Numeric conversion follows sorted traversal. The first
diagnostic run found 1,419 differences. Adjacent invalid bytes form a
single run in unquoted keys and basic strings. Extending an inline table
within another inline table reports a duplicate. Implementing those rules
in K removed the differences. The differential now compares the entire
message and rendered display including gutters, CRLF, underlines and
trailing newline. It also compares the optional byte range. Invalid UTF-8
uses the Rust UTF-8 boundary because toml::from_str requires a str.

The scratch bridge copies the K message and range. Its Rust Error display
still runs in the integration tests. The standalone diagnostic formatter
uses the K position helper directly.

## Typed reads

The K interpreter uses field metadata extracted from the pinned consumers.
All nine schemas passed one million generated comparisons each including
valid fields, nested tags, malformed input, defaults, typed refusals and
text. The generator varies field values and order within a set of templates.
The oracle compares each successful projection after serializing the Rust
struct into a Value. The Unit workspace field is skipped by the derive
and represented by unit in scratch. Its ignored reason is excluded from
the projection. We also exercised 792 actual documents (including Cargo.lock
and all available loop unit files). These results do not cover all serde
customizations, generic Rust traits or consumer business rules.

The compiler rejected a helper returning a subslice, then rejected project
on the parameter. Inlining two simple window expressions avoided that
interface. Splitting default generation out of the iterative traversal
resolved a Lean cutpoint failure.

## Serialization

Compared document and inline formatting of Value trees with the pinned
crate. The render differential uses all readable valid fixtures, boundaries,
tree files and a million generated documents. It compares exact bytes even
for unsupported top-level arrays and scalars. The K emitter distinguishes
array-of-table sections from mixed arrays, preserves datetime precision
and chooses literal or escaped delimiters from each string. Generic
Serialize implementations still require a mapping to a Value tree.

The import smoke test found that project is a reserved module name.
Changing the filename to projection.lsrk made both import cases pass.

## Typed conversions and edits

The first nine projections were followed by loop defects, the exception
map, the piece-table grow field and the loop ownership filter. The two
Value conversions use no span on conversion failure, add key names where
the Value deserializer does and accept dates as strings. Overflow and
length checks distinguish signed limits, unsigned ranges and tuples.
For projection errors the K output carries the optional range as well
as the complete display text. The harness checks both. A point probe
of an escaped backspace and combining mark exposed a difference from
Rust Debug. The static transitions in projection.lsrk now come from the
pinned Rust string formatter across all Unicode scalar values. The
runner regenerates and checks the transition table byte for byte.

The edit API uses caller-owned handles and detached rows. Removing a
node with two children grafts its successor and balances both affected
paths. This keeps other handles stable. Mutation and lookup use the same
search order. Retain accepts one predicate decision per sorted key and
removes rejected nodes in O(k log k) comparisons. An insert checks the
parent chain for cycles, adding work proportional to nesting depth.
Array indexing follows sibling links. Reusing an offset before the end
of a loan or supplying a corrupted tape is outside the interface.

The direct oracle checks a million operation sequences including missing
indices and invalid path bytes. It gets both immutable and mutable panic
texts by catching Rust panics before the timed loop. A separate million
Apple manifest trees exercise the literal shape. The harness also checks
Value and Table FromStr independently on reader inputs. The Rust wrapper
in the integration copy retains serde visitors and owned map operations.
The direct tests compare the K implementations independently.

## Snapshot 006 and memory

The snapshot refresh brought in the shared fields records, the Unicode
tables and the revised number module. The runner checks each copy against
the available published snapshots and prints the newest byte match.
At that release standalone exports used the recorded 006 hashes. Snapshot 006 itself
still carries the earlier TOML interface. Snapshot 007 now carries the 16-word reader. Additional TOML modules
ship alongside the reader source in this crate.

On the [v2 samples](oracle/bench-v2.csv), median time after two warmup
pairs for 10,000 parse-and-lookup operations was 19,085,750 ns Rust and
10,997,000 ns K. The median paired ratio was 0.557. The allocator reported
27 Rust calls requesting 9,663 bytes, zero K calls and a reusable K loan
of 1,152 bytes for a 99-byte input. Shared-host noise is visible in the
individual samples. The table-width run above uses the same v2 index
with the earlier vendored dependencies.

## Ordered records and expression windows

The SDK ledger is a Serialize struct. Its declared order differs from
the order of keys in a Value table. Its unsigned fields also have the
full u64 range. The K record writer takes a compact field list, raw
string windows and scalar bits. It preserves that order and writes u64
directly. The test derives are extracted from the pinned SDK ledger
source for the Rust comparison. The K input contains raw fields.

The other consumer with special syntax is the Apple world manifest.
The test extracts the pinned macro body and runs the Rust macro with
a changing package string. K quotes that raw string, replaces the
expression at the supplied byte offsets and reads the resulting
document. Quotes, line endings, backslashes and NUL in the input are
data. Callers select expression windows. Evaluating an arbitrary Rust
token stream is beyond the K interface.

The initial encoder import test reported `[LSR0102] unknown K function
be_position`. The test had reached for a private helper. The positive
u32 output range is now a public checked predicate exercised at zero,
one, u32::MAX and one past it. The first full integration attempt using
the newer overlay also found that its fault injection wrote a literal
backslash and n before an if statement. Fixing the injected line break
allowed both forced bypasses to fail at runtime.

## Failure injection

The scratch library overlay returns early on demand at the parse or
position entry. The reference comparisons independently force a return
from the scratch ABI bindings, leaving output buffers untouched. Each
bypass must both log its execution and cause a Rust assertion failure.

The km-*.tsv files are development samples of 40 changes per run,
including intermediate revisions. The projection module has samples
both before and after the Value conversions. Additional tests cover
empty buffers, full last slots, short projections, nonprinting Unicode,
implicit defaults, tuple boundaries, insertion into inline tables,
replacement links, detached roots and the signed error text. See
mutation-survivors.tsv for unchanged behavior or unreachable paths on
valid inputs. The named seeds in mutations.tsv, project.tsv, map.tsv,
render.tsv and encode.tsv must compile and produce runtime test failures.
The fixed seeds and random samples overlap. Their counts are separate.

## Earlier results on compiler 2f0700f0

The primary and encoder stages were run separately during development.
The primary stage passed 488 K tests and the encoder stage passed 11,
each on optimized native, ASan/UBSan, Pilot and wasm32. Sibling imports
passed 2 and 11 tests respectively. All 111 named changes yielded runtime
failures. Fifteen direct entry bypasses and both integration bypasses
failed as intended. The overlay passed eight original units, nine
doctests, one regression and six piece-table tests.

For each target the main K assembly had 1,354 Lean-approved sites and
986 residuals. The encoder assembly had 1,289 approved and 879 residuals.
These assemblies overlap. The 17 main and three additional public
functions passed no_alloc certification. The check now invokes both
stages in sequence. The earlier evidence combined both runs after checking
each implementation hash and the runtime arms for agreement.

The native comparisons reported no mismatch in 1,500,979 cases per
reader and 1,260 tree files. Each of thirteen projection shapes passed
one million generated cases. The typed set also included 794 real files.
Document and inline writing, mutable operation sequences and ordered
ledger plus dynamic manifest serialization each passed a million cases.
Repeated templates and overlap between the corpora preclude treating
these counts as distinct real applications or an exhaustive proof.

## Second audit and compiler update 4

The first replay after adding 13 numeric extension and control cases
failed two batches. The deferred error's word already held the conversion
class, but the extension code inspected only the common failed-number
tag. Passing word 7 into both conflict paths preserves the float message
even though conversion reporting waits for ordered traversal. The
array-of-tables case was unreachable there because path walking had
already selected the most recent element.

A million targeted inputs combine twelve numeric spellings, eight
extension forms, alternate spellings of the same key or a different key,
three line endings or comment forms, three dot separators and varying
child names. Of those, 83,320 parsed successfully. Both K modes agreed
with the pinned crate on all cases, including complete error text.
The original million generated documents and 500,000 fixture edits
still run. At 9d7587d8 the adapter replayed 952 UTF-8 refusals with both
Rust entry points and compared span, message and display individually.

The native verification JSON for the main assembly on 9d7587d8 showed
995 residual sites. Of these, 477 involve arithmetic overflow, 401 bounds,
37 call preconditions, 37 slice takes, 28 slice tails, 9 negations and
6 divisors. The new reads in bt_path each retain a check on node+7 and
a bounds check on that word. The table lookup returns a previously
reserved 16-word node. The header recovery increment also remains
checked. The helper scans at most the remaining bytes of the input.
The compiler retains these runtime checks. A passing certification
does not imply that every site was statically discharged.

## Third check and snapshot 007

The audit's eight-step lookup mutation passed 216 reader tests. A complete
eight-level binary tree can have at most 255 nodes. The new matched cases
insert zero-padded names in ascending order. The 255-key case passes
even with the shorter walk. The 256-key case and the audit's unpadded
300-key case require a ninth step. Rust generates all expected keys,
values, spans and traversal order. The new tests raised the fixture
replay capacity to 301 events. Two lookup arrays sized for 1,024 nodes
exhausted the debug Wasm stack after the event buffer grew. Giving
each 301 slots suffices even when the event buffer is completely full.

The document adapter now checks 957 UTF-8 refusals through each entry
point. For valid input it supplies DeInteger and DeFloat
with converted bits and separately rendered strings. The numeric
accessors select the bits when present. Standalone literals still use
their Rust constructors. K also produces the line and caret that wrap
the message. The packaged position tests continue to call the private
position helper, which is otherwise unused by the Rust library after
this change. That accounts for the two dead-code warnings in the scratch
build. Compared with the 9d7587d8 reader verification, compiler 335a4d45
removed one residual arithmetic overflow site in base_toml_context.
The native reader now has 1,349 approved and 994 residual sites.

The [007 timing samples](oracle/bench-007.csv) alternate the execution
order. After the first two of thirteen rounds, median times for 10,000
parse-and-lookup operations were 17,355,875 ns in Rust and 7,415,500 ns
in K. The median paired K/Rust ratio was 0.434. Other jobs were running on
the shared machine. These timings describe one workload. For the 99-byte
document the allocator recorded 27 Rust calls requesting 9,663 bytes.
K reused a 1,152-byte loan and requested zero heap bytes.
