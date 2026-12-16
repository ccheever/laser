# Markdown port observations

The sections follow the order of implementation. For the current storage
layout, see [the freeze review](#freeze-review-and-compiler-update-7)
and [the current interface](README.md#native-size-contract). Earlier
estimates and failure reports describe the revisions tested then.

## Initial slice before the revised instructions

The original video workload used 256 passes over 4,096 validated
strings with Unicode prefixes and nine suffixes. Both programs first check
all results. K includes UTF-8 validation and a generated binding, Rust has
a typed str. This is a boundary baseline on a shared machine. It cannot
establish shipping parity.

Video samples in execution order (milliseconds, maximum RSS bytes)

    Rust 33.053417 2768896   K 52.248042 2801664
    K    30.881417 2752512   Rust 21.346208 2752512
    Rust 22.902167 2703360   K 30.849750 2801664

K was slower. Both saw 466176 hits. Neither predicate allocates.
The first slice passed all three arms and 4,096 differential inputs.
Changing webm to webo failed all three arms. Lean approved 25/31 sites,
leaving six runtime checks including test code. The scalar decoder is
copied locally from examples/grapheme/kernel.lsrk.in.

The workspace command failed before compilation with
`can't checkout from 'https://github.com/expo/ibex3': you are in the offline mode (--offline)`.
The dependency is outside markdown. The isolated manifest links the pinned
sources, tests and document corpus, with the pinned workspace version and
edition. Release Cargo passed 20 units, 68 integration tests and one
doctest, with one ignored wall-clock test subsequently included in capture and integration.

The block and segment checkpoint matches 1,431 recorded calls (12 embeds,
1,418 ordinary and one split-fence call). The compiler rejected computed
for-loop cutpoints in initialization and figure iteration. Binding bounds
once made both pass. Lean then approved 452/945 sites. The indexed word
region trades memory for stable scalar references across helpers.

Inline reading matched 9,653 calls excluding atom configurations. Scope and
refusal/retry tests passed all three arms. The checked-in Unicode boundary
table stores transitions in char::is_alphanumeric for non-ASCII scalars.
The scanner stores partial code runs and pairs before resolving emphasis.
Lean approved 797/2045 sites including all reader outputs.

Toolbar samples matched 525 recorded calls. Before implementing newline,
the 28 seeded wire calls for that command failed with empty replacement
lists. After the split and renumber logic landed all 6,474 edit results
matched, including direct apply and the wire error strings. The byte
draft is sorted before mapping the final caret through the new text.

The initial literal fallback returned its write cursor as status. This
failed 447 reply vectors (first case expected 0:0:0: and got status 1493).
Returning the publication status fixed all of them. All 19,229 calls then
matched optimized native, forced-check ASan/UBSan and Wasm32. The full
Pilot run is limited by fixed storage and fuel (lane BLOCKERS.md). This
checkpoint does not claim rung 2.

## First gate before the independent audit

The new [gate](check.sh) records the pins, host, commands and counts in
[evidence.json](evidence.json). It follows the updated [port rules](../PORTING.md).
All counters below are observations of this lane on the shared host.
No part of this experiment replaces shipping Rust.

The single permitted Cargo fetch populated scratch/cargo for the full
pinned workspace after the offline failure above. The isolated reference
uses stock markdown/src and markdown/tests with links to the same corpus.
The observer builds a second test binary. Only that binary redirects calls
through logging functions, preserving the assertions and linking the stock
rlib. Its worker threads have no test names, so their requests use the tag
documents. The original private style test uses the K selection rows in
the overlay. The doctest runs through Cargo there as well.

The capture binary ran 92 tests, with 88 public test bodies and four
additional boundary and random generators. Seeds 1045 and 777 generate
512 and 8,192 strings respectively, each checked in eight operations.
The larger seed initially reported

    matched 65532 ... failed 4 Counter({1: 1, 2: 1, 3: 1, 7: 1})

One quote continuation added emphasis in both styles, removed an underscore
from plain text and changed piece weights. The first differing span included
[60,62,2,""]. The preceding character of a continuation is a logical newline
even when a quote marker immediately precedes its first byte. The scanner
and URL checks now use the content column at that boundary.

The initial mutation run reported

    widget replayed 84838 vectors on Wasm32
    refused 34/35 mutations

The corpus did not distinguish one of the widget aliases. The observer now
includes that fence between identical text runs. It records offsets and
lengths for nonempty segment borrows and distinguishes owned from borrowed
image targets. Comparing text alone would miss an adapter that borrowed
the first duplicate every time. Wire command names also use byte lengths,
so embedded NULs reach command validation.

The first complete native library and K replay driver were checked with Lean.
1,660 of 4,184 CheckIr sites were approved and 2,524 retained dynamic checks.
There are no entry postconditions. Lean checks eligible safety obligations,
while behavioral evidence comes from the oracle. Optimized native, the
forced-check ASan/UBSan executable and freestanding Wasm32 each matched
84,849 operations. The stream contains input bytes, configuration,
selection, ordered outputs, literal errors and bit patterns for floating
fields. Counts can change when an upstream stress test retries. Mutation
indices are local to the captured stream because thread order varies.

## Ownership and compiler limits

The crate has no host work or workspace dependencies. K handles line
grouping, emphasis and link pairing, UTF-16 offsets, JSON strings, atom
configuration, the face index, rendering, selection and editing. The
adapter copies declarations and test bodies into a scratch workspace and
marshals the concrete Rust types. It does not call the pinned parser.
Rust still allocates returned Rust vectors, strings and maps. One K call
validates the input and partitions a caller-owned region, with a directory,
per-byte columns, row tables and an append cursor. Region reuse releases
all temporary values. No in-flight work survives a failed call.

Local helpers include UTF-8 validation and scalar decoding in offsets,
Unicode whitespace and byte search in base, alphanumeric boundaries in
unicode, decimal output in base, JSON escaping in wire and string decoding
in json. Regenerating the Unicode table with oracle/unicode.rs matched
byte for byte. There was no numbered base snapshot in the merged tree.
The updated compiler pin dc92ac9bdf9c69cb80b57c2959c232341494323a permits
native declaration-only integer records. The only record here is MdScalar,
private to offsets. No duplicate declaration or record-driven join could
be removed. The portable build joins helpers and shared constants in a
fixed order for test, native and Wasm.

Flat storage simplifies lending, but even ASCII inputs allocate a full
UTF-16 column. The maximum replay region was 53,646,336 u32 words, about
205 MiB, before the vector buffer or Rust materialization. Large faces
use a sorted linked index with linear search. The adapter re-encodes
materialized Atoms for each call. These are costs to revisit for adoption.
The adapter expects well-formed public values such as sorted disjoint
replacements and valid atom declarations. Arbitrary inconsistent structs,
all pathological sizes and a memory exhaustion trap are outside the evidence.

## Single baseline after the rule change

One invocation of check.sh bench, video-suffix, 4,096 strings times 256.
Both optimized programs checked 4,096 results and counted 466,176 hits.
Loop times exclude setup. Process peak RSS includes it.

| Arm | ms | peak RSS bytes |
|---|---:|---:|
| Rust | 24.973125 | 2,834,432 |
| K | 34.815750 | 2,785,280 |

K took longer on this run. Both programs include the two implementations
for the equality check. The sample overlapped gate work on a shared host.
It says little about full reader or editor cost. No timing gate was used.

## Initial sampled Pilot gate

The 48 three-arm tests passed in 283,426.52 ms, including 45 batches
of 1,580 requests, private selection scope, admission refusal and retry,
and short output and retry. The test program includes every ordinary
fixture request through 512 source bytes. For random and document calls
it includes the first request per operation and 24-byte length bucket
through that cutoff, separately per pool. audit.py checks the multiset
decoded from the test literals against the selected captured requests.
This is sampling. For example, 335 of 374 autolink requests and 59 of
67 title requests went through Pilot. The full suites went through all
other runners.

A document reached 419,048 bytes. The current test runner cannot accept
the region for that input. With FixedArray[u32,1048577] it reports

    [LSR0102] FixedArray[T, N] requires positive integer length N <= 1048576

The runner also gives each test 5,000,000 fuel. Initializing the
per-byte tables alone takes more iterations on that document. A bulk
test driver with borrowed storage, explicit fuel and external fixture
data would allow the same md_replay call in Pilot. No Rust replacement
was added for this gap. Tests on generated native code and Wasm use
the full stream and dynamically allocated input and scratch slices.

The ledger preserves the exact scope counts in BRIEF.md. A cross-check
with newline counts initially failed on atoms.rs (556 versus 557). All
18 totals match splitting on newline including the trailing empty line.
Scaffolding counts in the README use wc -l. No generated binding is counted.

During the run the interactive zsh wrapper used to print the tail of a
log said `read-only variable: status` after the benchmark had printed
both samples. That variable is special in zsh. The same outer wrapper
was used to launch the gate. The scripts use bash and Python. Check the
retained samples above and the per-command exit codes written by run.py.
The benchmark was run once.

## First sensitivity and integration run

All 42 seeded K edits were rejected. The runner builds each changed
module with Lean, replays the full stream until the first difference
and requires a one-based failing case with successful ABI status.
Traps and build errors do not qualify. The widget seed now differs at
case 70,932 in this capture.

The integrated overlay passed 20 unit tests, 69 integration tests
including the normally ignored stress case and one doctest. A filtered
child process of the stress test repeats an existing case and adds no
new test to that count. The real dependent llp-terminal passed three
reader tests. Its reader uses segments, pieces and plain. All gate
commands have zero exit status in evidence.json.

The first ledger advanced only atoms_tests.rs (91/91 requests),
code_spans/mod.rs (59/59) and commands/mod.rs (175/175) to rung 3.
Their captured inputs are fully represented on Pilot, their behaviors
have refused mutations and the adapter passed both suites. Other rows
stayed at rung 1 pending full three-arm replay. This conservative accounting
keeps the untested portion of the Pilot stream visible despite the
successful integrated run.

## Independent audit revision

This section supersedes the sampled gate above. At the updated porting
merge the active compiler pin remained dc92ac9bdf9c69cb80b57c2959c232341494323a.
Snapshot 002 had appeared. The UTF-8 decoder in offsets was replaced by a
length check on base_validate, with vendor/base/text.lsrk copied unchanged.
The other local helpers differ from the snapshot interfaces. For example
the atom parser accepts the original restricted JSON dialect, stores only
fields of interest and keeps first-field semantics. Wire strings must
escape control characters with the exact spelling of the Rust crate.
Character classes are stored as committed alphanumeric boundaries, distinct
from case maps.

### K storage and the test limits

Pilot copies a Val::Slice of interpreter values at function calls and
copies back edited parameters. A 32-bit integer therefore occupies a
whole interpreter value. Val::Bytes uses one byte per element. The K port
now reads the same word layout from bytes with read_u32_le and writes
four bytes in md_store. The same source runs on every arm and through
the Rust adapter. The old 45-batch sample took 17.46 seconds in a
development check with the packed layout. The earlier word-array test
took 283.43 seconds including three additional private tests. These
are test-driver observations on a shared machine. The single paired
video-suffix sample above remains the timing baseline for the earlier
predicate implementation.

The trade-off is more explicit field accesses and more residual checks.
Lean approved 1,493 of 5,708 sites, leaving 4,215 dynamic checks.
The native scratch footprint for the largest full run remains about
205 MiB. The byte slice also imposes a 32-bit byte length on the region.
A standalone build with RUST_TREE and KPORT unset produced a byte-identical
joined K source to the one used by the full gate.

The minimal fixed-array and fuel probes produced the following failures.

    [LSR0102] FixedArray[T, N] requires positive integer length N <= 1048576
    FAIL test_md_loop: pilot=Err("Trap(FuelExhausted)") arm1=`test_md_loop 0 0` arm2=`test_md_loop 0 0`

A second edit-loan probe failed with

    [LSR1003] aliasing conflict on `w`: cannot acquire Shared access while Exclusive lock (from 204..223) is active (Law 1)

Declare scalar operands first. The small computed-bound example now
builds with two residuals. Reproducers are in the lane root under repro.

### One Pilot request per original call

The observer ran 93 tests. It retained every request, including repeated
ones and 69,632 seeded random operations. All 84,872 original requests
matched through optimized native, forced-check ASan/UBSan and Wasm.
Each original is paired with exactly one Pilot request. The fixed allocation
is 4 times (4,096 + 96 times the source length + argument bytes + 12
times the combined configuration bytes). Consequently 2,688 plain source
bytes fit exactly. No in-limit input was reduced. Of 3,596 oversize
inputs, 3,528 came from the repository corpus and 68 from stress families.
All remaining 81,276 run unchanged, including the UTF-8 reply size edges.

[small.rs](oracle/small.rs) asks the stock Rust functions to evaluate
each smaller input. It contracts long periodic runs, retaining 33 levels
where crossing the depth-32 limit matters. Distinct, repeated and unused
footnotes keep their relative roles. Corpus read operations use compact
examples of the block kinds and span flags in that document. A segment
limit scales down if the input originally exceeded it. Edit and reveal
requests retain local line text and UTF-16 position, with fence context
for code. This preserves the operation and the targeted syntax path.
It does not establish identical internal branch traces, full-document
interactions, linear-time behavior or stresses at the original size in
Pilot. The two native arms and Wasm cover those full input values.

The gate splits the Pilot stream into 2,215 batches in 32 source files.
Each invocation is checked for its exit status and exact three-arm count.
The second audit decodes the actual literals, checks their multiset against
the individual request pairs, compares the full input file with the
original calls, and checks the passing program hashes. Zero tests or a
missing command prevents a complete result. Evidence records the sizes,
per-module breakdown, source hashes and program outcomes.

### Boundary checks and adapter dispatch

An additional 95 calls from [edges.rs](oracle/edges.rs) cover malformed
JSON and UTF-16 surrogate pairs, depth limits, command names and heading
levels, edit refusals in code, nested links, and the 2,048-byte and
32-run limits. These ran as nine three-arm batches, a forced-check replay
and Wasm. Five additional misuse tests passed alongside them, plus four
tests of private state, retry and invalid fields in reader_test. The
malformed UTF-8 inputs and partial work regions have no safe Rust str
equivalent. Mutation case numbers refer to the extra 95 cases followed
by the original stream, checked first on the unmutated Wasm build.

The current adapter dispatches even the range constructors, kind-count
predicate, provider name and face position to K at runtime. The lookup
index maps back to a borrowed Rust value. The provider name is matched
against static Rust strings for the return lifetime. The overlay script
extracts Rust type declarations and intact tests from the pinned sources.
It computes no Markdown answers at build time. The integrated suite
exercises the public API and a private selection row view. The real
dependent is apps/llp, whose reader calls segments, pieces and plain.

All 52 edited K programs built successfully and produced concrete
differing requests. The result list in evidence.json records the index
of each first difference. Nine private tests and 2,224 vector batches
passed on all three arms. Of the combined 84,967 differential cases,
81,371 used the original request on Pilot and 3,596 used the paired
smaller request there. No fixture was omitted.

The refreshed K overlay passed 20 unit tests, 69 integration tests and
one doctest, including the ignored stress test. A byte comparison
against the pinned Rust tree confirmed the three embedded unit-test
bodies in reply, segment and style, plus 11 test, fixture and dependent
files. The filtered subprocess belongs to the nesting test and is
counted once.

All three llp-terminal reader tests passed on the fresh workspace.
The complete check.sh invocation exited zero. Under the updated rule
allowing a smaller same-operation witness for an individually oversized
input, all 12 source and six test rows now have rung 3 evidence. Rung 4
belongs to the coordinator.

## Clean-checkout audit preparation

The compiler update did not flag any Markdown sites in the silent-findings
list. Scale and indentation use typed f32 locals in pieces.lsrk. On the
first rerun with Rust 1.100.1, reference compilation passed but the
observer picked a library left in an old Cargo output directory.

    error[E0514]: found crate exact_markdown compiled by an incompatible version of rustc
    error[E0432]: unresolved import Command
    error: aborting due to 2 previous errors

The harness now takes the rlib named by that run's Cargo artifact message.
The gate records rustc output, the compiler pin supplied with the binary
and its SHA-256. Evidence and logs go into the build directory. The
committed evidence is a copy taken after success.

The integrated adapter formerly converted public atom fields back to
parse inputs. That was lossy if a caller edited a record. For example,
Rust retains a face at the empty key in a manually constructed map, but
parsing its serialization drops the row. An explicit materialized-record
flag now preserves empty keys, names, prefixes, noncanonical directions
and the case of a supplied scheme. Scheme and Relative have different
field names in this mode. The extra tests use both Rust constructions
and the K adapter. The adapter probe writes a marker only after successful
K dispatch in each suite, with separate paths in a fresh overlay.

Input lengths and segment limits must fit u32. The region estimate uses
wider arithmetic with a checked conversion to the slice width. Growth is
checked before allocation. The overlong-reply path needs only a directory.
Misordered replacements panic in the original slice expression. The K
entry returns 3 and the adapter tests inspect the resulting panic payload.
A reversed range by itself is legal and clips its end to the start.
The precedence tests combine invalid text, short storage, invalid
configuration and malformed fields. Source and argument validation precede
admission, then configuration encoding, configuration space and tag checks.
The special reply path validates just the source before its directory check.

The ledger counts newline bytes at the Rust pin. The 18-file manifest
counted an extra line per file. The resulting totals are 5,202 source
lines and 3,396 test lines. A separate native replay instruments a copy
of emitted C at function entry and fails for a missing definition or
unvisited local function. It excludes the oracle, tests and shared base
snapshot. Only base_scalar and base_validate serve Markdown. Additional
snapshot tests exercise the rest of that file separately.

## Independent review of the clean checkout, December 15

The first external verdict was REFUTED. Matching the repository tests
and exercising each K entry did not cover combined syntax. The first
native replay of the review cases included these differences.

| Input | Stock Rust | K before correction |
|---|---|---|
| Two ticks, space, LF, space, two ticks | Space, LF, space | LF |
| Bare YouTube URL ending in a close parenthesis | Embed | Body |
| Three ticks, tilde, space | One open fence with empty language | OverflowTrap |
| JSON label with signed escape \u+041 | A | Missing face |

The original run had 47 differences among 785 requests. After the fixes
the differences disappeared. The audit response identifies the production
change and regression test for each class. The expanded test sequence
also covers compound generated requests, hidden markers and strict limits.
It checks rejections by applying the old edits to a disposable copy and
using the shipped corpus. A scan of 761 mutations found 73 initially
accepted. The regression list and equivalence arguments are disjoint.

On the old large-input probe the adapter reported

    Markdown workspace exceeds u32: TryFromIntError(PosOverflow)

The new estimate starts at the K source requirement with separate space
for auxiliary arguments and retries after a capacity refusal. This
moves the simple-source limit to 11,184,767 bytes, still bounded by the
single region. Reducing it further in memory cost would require a more
compact or sparse layout. The nested emphasis timing in the audit response
also leaves a quadratic path in both implementations. The original
video-suffix measurement above is a separate workload.

The adapter now caches the actual provider string returned by K. It
checks that K has already sorted the face rows and removed duplicates.
Absent optional ranges travel distinctly from a present empty range.
Regenerating the Unicode table with the pinned toolchain exposed a stale
transition at scalar 912. The full check compares generated and committed
tables byte for byte. The build-only path reads committed K directly.

The first new archive run passed but the shared executable changed
during the Pilot shards. The initial compiler hash differed from the
build-only hash. I discarded that evidence and added a hash check before
publishing a complete result. After merging update 3, I stopped an
intermediate run before Pilot to incorporate the newly posted Rust
guidance on generated tests and adapter bypass. The replacement uses
a private copy of the selected compiler and fresh build directories.

The million-input run exercises every typed entry on each iteration.
Comparisons use the raw public strings and scalar values or the derived
Debug representation of public records with matching types. This checks
record contents, not pointer identity or allocation. The existing
differential separately checks serialized ranges, borrowed versus owned
fields and float bits. The bypass check makes each generated binding
return zero in an isolated copy. It requires each corresponding test
to pass through the real binding and fail through the altered one.

The clean run on a70d1d604 took 20 minutes 17 seconds on macOS arm64.
Lean approved 1,505 of 5,774 sites in both the full and standalone runs.
Both retained 4,269 dynamic checks on identical joined source and compiler
hashes. See [the audit response](AUDIT-RESPONSE.md) and [evidence](evidence.json)
for the current results. Earlier measurements describe prior revisions.

## Second review on compiler update 4

The reviewer confirmed the ten source rows outside lib.rs and
segment.rs. The new regressions in 116aae996 failed on the merged
compiler before I changed K. The three large tests failed with

    Markdown workspace exceeds u32: TryFromIntError(PosOverflow)
    Markdown length or count exceeds u32: TryFromIntError(PosOverflow)

The exhaustive snapshot check reported 41 mapping differences. The
first four were U+0277, U+027C, U+A7DD and U+A7E2. The 006 text table
corrected them. The new quoted-atom and repeated-s timestamp cases
detect the other two faults in the review.

### Storage

The native caller used to multiply a pessimistic word estimate by four
before narrowing it for the byte ABI. This failed before K saw the
request. Compiler update 4 removes the old Pilot word-copy problem.
K now accepts a mutable u32 slice. All callers pass a count of elements,
including the direct C and Wasm replayers. Only source fields are byte
slices. The integration adapter supplies a small first loan, then grows
using K's checked request and the current capacity. Only a successful
request publishes an interval. The segment limit conversion saturates
because the test is against a distance between two input byte indices.

On a general request, rows for blocks are bounded by the number of LF
bytes plus one. Segmenting needs the source and columns through NEXT.
It does not build the inline index or convert a document to UTF-16.
Other operations use separate bounds, including seven words per byte
for JSON escaping, three for applying replacements, and a three-word
empty reply for an overlong source. The caller still needs enough
contiguous memory for the computed bound and output. With 12 million
bytes, a general parse requests at least 612 million words. The new
tests compare both plain and wire style on a structured document this
large. This is still expensive.

The replay driver retains its original conservative 1 MiB budget for a
single Pilot workspace, independently of the production request size.
A FixedArray of 1,048,577 u32 elements still fails with LSR0102 on
update 4. The compiler limit counts elements. The smaller budget also
keeps the existing fuel-tested batches and their paired Rust captures
comparable across these revisions.

### Time

A first change to the region alone reduced the 9 MB segment call from
302,053 to 102,257 µs. Scanning a single text line in groups of eight
bytes and skipping the block table reduced it to 511 µs. The high-bit
test rejects non-ASCII groups before subtracting a repeated space
byte. For groups of ASCII bytes, the first byte below 32 borrows and
sets its high bit, so propagation into a later lane cannot hide a
control byte. The tail uses scalar checks. Other input goes through
the general parser with full UTF-8 validation.

Nested emphasis had a different cost. Every matched pair repainted
its entire content range. Each consumed delimiter can belong to only
one pair. Store a start event at the final opening delimiter byte and
an end event at the first closing delimiter byte. The style scan
removes ends before visiting each byte and applies starts afterward.
Three counters preserve overlapping and nested styles. The low flags
for links and code survive this pass. The full paired timing series is
in [the audit response](AUDIT-RESPONSE.md). The original one-shot
video-suffix workload above was not repeated.

### Reproduction on update 4

Archive 950e3f22e passed on compiler 9d7587d8 with Rust 1.100.1.
The full run took 20 min 34 s. A standalone build without RUST_TREE
used identical joined K and compiler bytes. The archived crate had
identical hashes before and after both runs. Lean approved 1,893 of
4,426 sites with 2,533 residual. The 195 local functions all ran.
The 233 additional mutations yielded twelve new regression tests,
eight equivalences including one repeat and 213 immediate rejections.
[The clean rerun](AUDIT-RESPONSE.md#historical-clean-rerun-on-update-4) records
the test counts and the remaining host limits.

## Third review and compiler update 5

The reviewer found that a single paragraph of 20 million lines of
italic text needed more than u32::MAX scratch words. I reproduced
the panic on 0917df90f before changing dispatch. The stock result
contained 40 million bytes.

A single newline does not terminate a Markdown paragraph. A scanner
that flushes every line loses cross-line syntax, and a scanner that
flushes only paragraphs retains this entire input. The new unconfigured
plain path proposes 16 KiB windows and extends them through the ending
LF. The last block can require more context. A fence keeps its opening
line. Tables, possible figures and unresolved inline pairs stay in
the next window. An ordinary multiline body can end a window when
the next line can start independently and its markers are resolved.
A window with no safe cut grows geometrically. The caller retries on
insufficient capacity. K can publish a short selection without building
the full output. Temporary storage grows upward and result bytes grow
downward. They must not overlap. The final reversal restores byte order.

The broad native window experiment exposed the internal stream entry
in a scratch copy of generated C, preserving its body. Rust compared
400,000 documents at proposed widths 1 through 25, including partial
ranges and grammar fragments. The permanent tests use the public
adapter at production scale and test smaller windows inside K. The
paired 256 MB probe was memory-intensive. One exploratory run across
the four sizes reached 33,201,471,488 bytes maximum RSS for the process
running both libraries, so this is not a K-only memory measurement.

A third sweep sampled 153 changes including 32 in stream.lsrk. The
13 new non-equivalent cases now fail at individual vectors or guards.
That revision’s full run and resource limits are in the
[third review response](AUDIT-RESPONSE.md#third-review-december-15).
The earlier full counts refer to their respective revisions. The
video baseline remains the original one-shot measurement.

## Fourth review and compiler update 6

At 3991121d1 all seven large reproductions failed on the old interface.
The stock operation completed in every comparison. The adapter reached
its last u32 loan and reported the following panic.

    Markdown exhausted the addressable word region

Counting physical lines is useful for sizing, but cannot bound an
unresolved paragraph. The change keeps that paragraph intact and
widens the storage addresses. The full-document specializations share
the original K parser and its byte-based source coordinates. The K
source generator replaces a word reference with a call selecting the
bank and local index. It snapshots both counted-loop endpoints and
advances the induction variable before the loop body, preserving
continue and break. It leaves the u64 wrapping footnote arithmetic
alone. Selection endpoints after an edit narrow to u32 as in Rust.
See [the generator](oracle/widen.py) and [the contract](README.md#native-size-contract).

I tried rows of multiple u64 fields. On this pin a mutable record-slice
ABI computes the byte count and checks it against INT32_MAX. Scalar
slices of u64 have u32 element counts and support a larger address
range on native64. Using a long list of disjoint banks also has a
measurable cost. In scratch the 128-descriptor prototype took about
1.7 seconds of CPU for a one-million-byte plain request. A four-bank
prototype took about 0.03 seconds. The shipped eight-bank version
covers the 256 MB cases with room for output, and larger loans switch
to the full list. The wide variants rely on zero-filled storage and
omit the reusable workspace's pass over every unused column.

The initial paired run of [the six-operation comparison](oracle/ceiling.rs)
and a real 4 GiB refusal test took 210 seconds on a shared machine.
The process peaked at 37,059,903,488 bytes resident including the stock
implementation. The 256 MB input is one paragraph with markup at both
ends and a selection near the far end. The comparison checks exact bytes
or full Debug values. The 4 GiB minus one check exercises reply admission,
which can answer without a full parse. The wide replay also uses small
bank strides so every bank boundary is reachable on the committed corpus
and a long string of escaped zero bytes. Real memory remains a condition
of running a dense parse. A complete 4 GiB parse was not measured.


## Freeze review and compiler update 7

The previous test at the u32 boundary encoded an assumption about a
binding as a Markdown result. Rust can answer Bold immediately for an
arbitrarily long argument. The old adapter checked every length before
calling K, so its empty result differed from Rust. The same preflight
lost the append to a nonempty JSON buffer. The replacement tests failed
on the old adapter for Bold, Heading, Link, JSON and video. They now
compare stock values directly.

The wire operations need very little state. A command name has a
bounded vocabulary. Every valid heading prefix after an optional plus
is a decimal number in 0 through 6. A larger prefix can never return to
range, even with an arbitrary number of following digits. Trailing path
bytes and a flag for the start of a query or fragment suffice for video.
JSON requires the two outer quote positions and UTF-8 boundaries at
each append. The actual large JSON test compared 4,294,967,302 bytes
including the original four-byte prefix.

Staged documents use the full parser after byte expansion. Keeping the
source at word 128 lets every scanner use its usual byte offsets. The
host loans windows into the region, adds the newline counts from K and
passes lengths to the parser. A test driver initially counted a literal
backslash followed by n as a line break. A two-line quoted-code input
showed overlapping block rows on that driver. Counting byte 10 resolved
it. The 128-bank replay now compares the staged path as well as the
contiguous path, excluding the dedicated video operation from staging.

An actual byte offset can now equal 4,294,967,295. The staged segment
format therefore uses u64::MAX as the owned-string marker. String byte
counts also need the wider representation. Published UTF-16 offsets
still use u32. For ASCII, Rust clips the byte position before casting.
For non-ASCII, its table increments a u32 prefix counter. K reports the
carry and the adapter applies the active Rust overflow checking policy.
The isolated test compares the final increment with overflow checks
enabled and disabled independently of debug assertions. It does not
allocate the full four-billion-row table.

The review's heading mutation and two input-dependent shortcuts passed
the old checks. The new checks include both sides of the heading cap
and the reply cap. A fresh trace distinguishes a correct stock answer
from a missing K call. A changed return value or redirected binding
distinguishes use of K's answer from a discarded call. In each control
the unperturbed fixture must still agree with Rust. The negative test
requires a failure at the selected entry.

The 84,872-call trial and the 84,874-call archive capture both produced
72,586 distinct mutation fixtures with the same decompressed hash.
The extra calls affected the Pilot companion count. The archive used
81,276 original inputs and 3,598 reduced cases in 2,215 batches.
[The audit response](AUDIT-RESPONSE.md) records the final run and
the untested capacity bound. Historical timings above belong to the
compiler and host load on each earlier run.

## December 16, 2026. Extending the native workspace

On the merged 31a620780c tree the unmodified gate passed with 84,872
captured requests. The 52 named seeds and 96 previously accepted edits
all failed their comparisons. The [baseline](oracle/baseline-10.json)
also records the compiler, source and shard hashes. Replaying the new
reduced-width adapter test against that implementation failed at split
case 15. It returned an empty string for repeated lines beginning with
an ASCII letter and a shell emoji. Rust returned text. The same adapter
branch would need 128 simultaneous full-width banks to fail at the real
limit. Reducing the width makes the difference observable on this host.

A wider index solves addressing inside a region. It cannot supply a
variable number of simultaneous disjoint ABI slices. The key constraint
is to retain the operand stack as well as the parser tables at a page
miss. The same expression can read from three parts of the workspace
and write to a fourth. Restarting the expression could repeat an edit
or visit the same missing page indefinitely. The paged program instead
retries just the access. The directory fits in the continuation, so a
change in backing storage cannot evict its own resumption state.

The first full paged comparison failed at request 433. The lowering
assigned the wrapping multiply and wrapping add opcodes in reverse
order, changing a footnote lookup. After fixing the mapping, all
72,540 staged vectors matched with 67,704 page changes. Video uses the
separate suffix API. The quick Rust trials compared 4,096 generated
styles with 16-word banks and 4,096 inputs per typed entry. The new
staging fixture checks 27 results including the formerly empty case.

The capped sweeps used two jobs, 40 faults per new file and seed 10.
The fast stage compared 512 recorded cases and checked policy boundaries.
The unchanged full stage passed before each sweep. The runtime rejected
36 edits and the program rejected 38. No kmutate timeouts occurred.
A reduced frame declaration passed the initial corpus. The new
test_pg_short_frame fails on that exact edit and passes on the original.
The remaining five survivors are in the equivalence ledger. A check
of each named seed now locates the exact Rust input and answer by
digest, allowing capture order to vary. No mutation count is transferred
to a new compiler pin.

The final full check passed in 16 minutes 49 seconds. The Rust-free
build took 17 seconds and matched the compiler and four source digests.
The run checked one million inputs per typed entry plus one million
forced paged styles. All 27 staged results matched. The adapter controls
refused 30 of 30 post-call substitutions. The paired 9 MB segment
operation took 792 µs in Rust and 531 µs in K. Styling 8,506,923 bytes
took 47,331 µs in Rust and 4,566 µs in K. For 100,000 stars, styling
took 129 µs in Rust and 3,117 µs in K. These single calls reflect host
load. The one-shot video baseline was left unchanged.

## December 16. Publishing the Apple wire interface

The 41-line Apple entry accepts a byte-counted source, but command
and argument have C string lifetimes. It validates even an argument
ignored by the style branch. An empty command selects style. Only
style interprets a start of u32::MAX as no selection. The ordinary
wire edit API still treats an empty command as an unknown command.
The [export contract](EXPORTS.md) separates these two entry points.

A consumer can import the range record and the two typed calls from
a sibling. Each copy of the parser includes its own private vendored
validation helpers. The C provider requests direct scratch first.
If a field or a retry exceeds that route, it uses the existing staged
K continuation with a single active page. This avoids asking a new
consumer to implement the 8- and 128-descriptor variants. It can
cost more time on large documents. K preserves UTF-8 state across
arbitrary page boundaries and fills the final allocation over as many
loans as necessary. The host retains each result until release. The
old Rust release function cannot free the new C allocation.

The six original Apple examples are the first six fixed cases. The
test runner compiles the unmodified Apple C entry and release alongside
the pinned reference library. It compares the exact JSON or null, then
releases each result through its own provider. The comparison includes
embedded source NULs, all commands, malformed continuation bytes, late
invalid arguments, selection sentinels and supplementary characters.
The native sanitizer test keeps two results live, releases one and
checks the second before freeing it. Split tests use widths down to
one word. The 4 GiB boundary is checked in planning, without allocating
a dense four-billion-byte document for this consumer.

The shared sweep used seed 11, two jobs and 40 edits. The fast stage
replayed the fixed answers at full and one-word widths. The remaining
cases ran at seven widths. The initial result was 38 refusals including
one stalled copy stopped by the replay alarm and two survivors. The new
private tests reject both survivors and the stall by result. The
unchanged program returns 0. The exact edits on lines 28, 125 and 222
return 1, 3 and 7 respectively. They exercise invalid field priority
when scratch is short, empty publication and progress across a page end.
The [provider ledger](oracle/shared-mutations.tsv) preserves the original
outcomes. Run python3 oracle/shared_guards.py to replay these three.
The [manifest](oracle/shared-sweep.json) pins the joined core, helper
sources, tests, cached Rust answers and compiler separately from the
unchanged crate-level sweeps.
