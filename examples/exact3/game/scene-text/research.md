# Scene text study

## Canonical paths

The first slice scans three kinds of step in one pass and writes only into
a window no larger than the input. The returned length publishes the prefix.
Every allowed character is ASCII. The decimal index ceiling is the 64-bit
Rust host's usize maximum even when the kernel runs in Wasm. A 32-bit
native tool would need a different bound. The emitter preserves a single
zero after discarding leading zeros. K selects spans, constructs the edited
text and requests successive files and the final scene check. Rust runs
that check.

The oracle extracts paths from edit_tests.rs and adds byte, length and
overflow boundaries. Three-arm replay checks length and every successful
byte. The native comparison includes the full path refusal and one million
seeded paths. The baseline in oracle/bench.csv alternates two processes per
pair for seven pairs, each doing 100,000 passes over four paths, one refused.
The median was 17.91 ms for K and 55.00 ms for Rust, including allocation and
the native wrapper. Median process peaks were 2,211,840 and 2,310,144 bytes.
Rust builds a vector of owned strings. K writes a single buffer. This is a
small workload on a shared machine with no separate noise control. It gives
no evidence of whole-tool speed or suitability for shipping.

## Lexing

K advances by a validated UTF-8 scalar, tracks byte spans separately from
columns, and keeps an explicit signed delimiter depth. Every valid indentation
adds two spaces, making a single top width sufficient for dedent. A local arena
keeps faults ordered until the final token is written. The caller retries on
short destination. Vendored base snapshot 006 supplies scalar decoding,
encoding, hexadecimal digits and decimal padding. The unchanged private Rust
lexer is compiled with the matching reference types for differential testing.
Fixtures, generated lexical fragments and both development seeds compare
token order, positions, spans, string contents, fault positions and text.

## Comparison budgets and numbers

The near-name interface is incremental. K charges the candidate even if the
remaining budget is insufficient. The search stops requesting candidates when
credit runs out. K copies the
current winner into a caller-provided window and saves its byte length.
A short window asks for a retry without spending the budget twice. This matters
for path iterators that can contain a million entries. Rust still supplies the
iterator and the Cell containing the six state words between calls. The
distance row lives in a K arena. The Rust oracle exposes the remaining
credit for comparison after each query.

The number reader uses four u32 limbs. A later syntax error overrides an
earlier overflow. Decimal syntax accepts an arbitrarily large valid digit
sequence without converting its magnitude. These two helpers are local
because base_integer has a different width and separator grammar.

## Host and bake boundaries

The native tool's game build dependent is Lantern Isle. It reaches text
checking and baking in build/records.rs. The normal-edge test correctly
finds no runtime dependent. In the first overlay rustc could not find the
transitive bindings. With the dependency path present, all 211 tests ran
but rustdoc still failed to resolve the rlib. Passing the same encoded
flags to rustdoc fixed that failure. The overlay modifies only implementation
files in a scratch copy, retaining the original tests and Cargo manifests.

The K publication step issues lock, stage, assets, scene, Rust constants and
look output requests in order. The K lease and file jobs request each lock, write, callback, cleanup
and rename, including retry on a temporary file collision. Rust still
owns the guard, maps platform errors, supplies paths and handles the early
publication development seed. The resident interface
returns cumulative frame ends after validating the entire header. Payload UTF-8
is checked independently for each field. K selects the verb and writes the
common JSON replies, diagnostic arrays and encoded bake fields. Rust supplies
diagnostic fields and edit output. The description envelope and look
digest use the game data port and the core content digest. The emission walk
uses K arenas for its explicit stack and child cursors. Rust resolves the
include names to indices before that walk. K receives encoded look rows and
does not yet own their transport encoding.

## Parse, locate and recover

The parser uses a stack of open brackets and a preorder tape instead of
recursing through the text. Each row reserves room for a closing offset.
On refusal the write cursor rolls back to the previous line boundary and
K emits an error event. The consumer can skip an entire nested value using
its exclusive end. Record descent for an edit uses this property to skip
siblings. The adapter lends space proportional to tokens, including ten u32
words per token for the parse tape. In the integrated checker Rust still
reifies the tree, duplicating the pooled text. The editing path reads the
tape directly for lookup. K arenas release local work at return. Destination
buffers remain the caller's responsibility. A refused operation cannot
publish a partially written prefix.

The first arm-independent grammar replay compared counts and complete
fault strings but missed a one-level reduction of entity nesting. A tree
deeper than either ceiling yielded the same fault text. A new tree of
exactly 32 levels distinguishes the two. The native check separately
compares full debug renderings of the typed trees, including spans, and
compares fault values and joined-byte counts directly. The generated
oracle uses Rust's original parser source with its matching private types.
It also compares the result of parsing a single value on the same inputs.

The edit replay originally flagged offset 55657 on an invalid looks block.
One file without a matching block requests the next file. After the final
file this becomes Missing. The test now interprets that continuation at
end of input, and the vectors include valid looks blocks.

## Shapes, commands and baking

The projection uses core content's published six-word nodes and member
pairs. Nodes are accepted in declaration order. K checks child references,
hint layering, enum records, column and list bounds and nesting. A second
walk evaluates the exact byte count of only the shapes a bake requests.
It memoizes by the original node index and records visit counts even
under the scanned-variant development seed. The Rust oracle retains the
original shape_size body with view and counter scaffolding. It compares
size, work and cache reuse in reverse root order for valid generated
graphs. Graph generation is deliberately small. Hostile compact graphs
and the schema ceilings come from the Rust integration tests.

K also computes the postorder of the include graph with explicit stacks.
Its cycle record contains the edge, full length and at most seven indices.
The reference projection exposes the already computed length next to the
original formatted chain. K charges all names under ChainCollected even
when it can emit the same bounded result with fewer names. A mutation
found an omitted four-name case in the formatter. That case needs the
first four and last three even when those groups overlap.

The first attempt to place the command adapter inside the scratch core
crate conflicted with numeric_kind and check_command_extents. Removing
both duplicates still broke a nested Cargo fixture whose separate build
does not import st_k. The final adapter wraps the supplied Description
inside scene-text. Core's unmodified command-value and display K are
joined with the checker. The core crate and the nested fixture retain
their original sources. The look_build test has an intermittent nested Cargo failure. Its two
fixture packages intentionally produce a library with the same filename.
The nested build warned about the collision, then failed to remove
libshared_picture.rlib with OS error 2. This happened in both an early
development pass and a later full integration. The control and separate
integrated run passed the same unmodified test. No skip or test filter
was added. The check now saves a separate differential receipt before
starting Cargo. The optional concurrent mutation workers each run in an
isolated directory. The Rust test commands remain serial.

## Number conversion and provider copies

Snapshot 006 supplies text, radix, codec, fields and number. The joined
unit places the unchanged field declarations before number and omits
number's now-redundant sibling import. No type declaration is forked.
The core content and game data selectors take whole declarations from
the unchanged vendor copies. The game scene, asset and asset-bake
sources are retained for comparison. They are not linked as complete
replacement crates. Their gaps are visible in the corresponding upstream
coverage tables. The join is still needed for shared edited records,
private helpers, dependencies on other joined files and the combined ABI.

K multiplies decimal duration digits in reverse into an arena. It moves
the point before checking the four-limb result, preserving fractions whose
unshifted product would overflow u128. The DurationProduct seed checks
the earlier bound instead. The float path strips separators after grammar
validation, rounds directly to the requested width using base_float,
and rejects infinity. The seeded path rounds through binary64. The
integrated value checker still uses Rust for turns, quaternion conversion,
field filling, ranges and fault construction. Neither numeric kernel
proves equivalence of the entire value checker.

## Second pass on the checked compiler

I checked the joined definitions and call sites, byte comparisons, floating
point expressions, integer slice types and large local storage. There was
no outstanding silent-result finding against this crate in the shared
audit. Dynamic comparisons are exercised with offsets, unequal bytes,
empty windows and exact ends. The focused grammar suite now includes
the lexer helpers it calls. K uses four u32 limbs for magnitudes and
u64 slices for packed scalar data. The three-arm test harness uses larger
local arrays than the library. Wasm builds the latter.

An edit job asks for trim and value parsing, canonicalization, individual
file searches, splice and validation. Conflict records carry a role and
two byte ranges. The adapter obtains qualified names from the existing
description index. K decides whether the names conflict and renders the
refusal. The refusal formatter and Verdict share st_report for the separators
between diagnostic records. The catalog uses two indexed scans over names with cumulative
ends. Tool role, record form, lookup versus enumeration and the index
of the next candidate are explicit inputs. A separate admission job
requests parsing, field checking and command-value validation. These
requests still reach mixed implementations in other modules.

The tuning visitor exposes a continuation for array items and record
members. For comparison the adapter projects every Checked field,
including hole tags and target presence, offset sequences, and both ranges
of each field. Lengths separate byte windows. K compares the complete
projections and validity flags. Rust still short-circuits failed inputs
in this reader. An empty winner, an empty list, a missing value and a
failed read require distinct tags at these boundaries.

The expansion walk consumes the prior postorder one part at a time.
K folds child sizes with saturation, carries refusal status, charges visits
and selects the last equally large child. Path charges depend on whether
the child is a scene or prefab and whether a previous refusal prevents
retaining paths. The reference extracts the pinned fold and substitutes
indices for diagnostic construction. The full tests exercise the original
diagnostics. A separate K charge for schemas and rows refuses overflow
even with the schema ceiling disabled. The srgb8 reference extracts
the Rust length condition and radix conversion, including plus signs
within a pair that the lexer would normally exclude.

## Evidence limits

The [receipt](evidence.json) identifies the toolchain, source hash,
runtime calls, comparisons and refused mutations. The committed vectors
carry private helper answers and harvested fixtures, not a serialization
of every Rust integration test. Generated native comparisons cover more
cases than the three-arm vectors. The K-only tests cover state misuse,
allocation and size boundaries, frame transitions and publication order.
The Wasm execution is limited to canonical paths. The native CLI and
resident OS loop were not run in Wasm. No approval or verification of
the remaining Rust bodies follows from the Lean site counts.

The [adapter](oracle/adapter) replaces selected implementations in a fresh
copy, links the generated library in a separate rlib and leaves tests,
manifests and the reference checkout untouched. It traces a successful
K return once per test thread per binding. The bypass check returns an
error before the call and requires an otherwise passing case to fail at
that entry. The default test runner has Rust-only cases for Cargo, export
and hash laws. Worker-thread names alone do not identify their parent
test, so selected cases are rerun individually and attributed by process.
See coverage.csv for omissions.

The initial development run sampled 16 implementation files. The sweeps
covered 40 faults apiece for parse, edit, lex, near and
value, and four apiece elsewhere. Of 244 samples, 219 were refused, three
timed out and 22 survived. Timeouts were changed loops in near, lex and
the bake walk. They are inconclusive. Six equivalent changes are explained
in [the survivor table](mutation-survivors.tsv). Added probes cover
short lexer destinations, invalid digits and storage, candidate budget and
allocation, unused edges, invalid diagnostic or default UTF-8, name length
and overlapping chain groups. These were evolving source snapshots. The
sampled sweep was not exhaustive or repeated in full after later edits.
The separate named mutations in the receipt run on the checked-in code.

## Follow-up on the sampled survivors

Six of the 22 survivors have the equivalences in the table. I reapplied
the other 16 to the earlier implementation using the short probes and,
for the path limit and four-name cycle chain, their vector families.
Trying each possible position of repeated operators gave 18 distinct
changes. The first pass rejected 17. The remaining change combined the
identifier and message validity checks with AND in st_diagnostic. An
invalid file name still failed before either check. I added independent
bad UTF-8 for all seven fields. Both positions on that line now fail
test_st_bad_diagnostic. A fresh three-arm replay passed all 22 tests
after strengthening this probe. The three original timed-out mutations
are still inconclusive.

## Mutation checks on the expanded implementation

The second sweep used 40 faults per file in lex, grammar, parse, near,
edit, development and inspect. The test driver joins the implementation
from the mutated copy and uses committed Rust vectors plus boundary
tests. For instance, from this directory run

```sh
kmutate edit.lsrk --root . --run 'python3 -B oracle/sample.py edits' --jobs 2 --timeout 40
```

Use lex, grammar, paths, near, edits, panel and projection respectively
as the argument to sample.py. Of 280 attempts, 257 failed their tests,
20 survived and three timed out. Five survivors have explanations in
the table, two already recorded for lex, one in edit and two in
development. Reapplying the other 15 to the strengthened test families
rejected all 15. The numeric key following a dollar sign was essential
to distinguish the grammar mutation on line 165. The three timeouts
changed whitespace or comment progress in lex and the terminal index
of a UTF-8 walk in near. They remain inconclusive.

A further sample after adding the development topic function rejected
39 of 40. The other change at line 48 allows a zero-length successful
quote. A successful quote includes both delimiters. The repeat grammar sweep
rejected 40 of 40. The edit sweep rejected 39 of 40 with only the
documented redundant guard on line 99 surviving. The repeated inspect
sweep refused all 40.

## Clean checkout audit

The compiler pin comes from K_PIN in the environment. The Rust versions
are captured by rustc during the run. Cargo JSON gives the actual library
and dependency locations, including package-specific build directories.
The script checks provider copies, compiles the joined K directly and
places generated code, bindings, vectors, comparison results, overlays and
receipts under CARGO_TARGET_DIR. Generating answers in record mode
reproduced the current 18 files after adding lexer and resident cases.
Running k with RUST_TREE unset built the library and exercised Wasm in a Git archive. The full
check in the same archive left the crate unchanged. These measurements
are from macOS arm64. Linux x86-64 was not available for execution.

The adapter checks conversions to 32-bit offsets and counts. Packed words
separate the role or tag from the position. A malformed graph may have a
64-bit child index, so K rejects it before indexing. A well-formed header
over 64 MiB has a different refusal from a syntactically bad header.
K validates subsequent words and addition overflow before returning the
size error. The tests cross the 32-bit and 64-bit limits using decimal
counts without requiring those allocations. Projected slice sizes beyond
the ABI and resource exhaustion remain untested end to end.

The retained path charge multiplies with saturation. A division guard
and ordinary product linked on native on 9d7587d8. The Wasm linker
requested __multi3. A standalone rerun on 91ed8193 now links on Wasm. The implementation splits each operand into 32-bit halves.
Two nonzero high halves already exceed the maximum. Otherwise at most
one cross product is nonzero. Check it before the left shift and saturate
the last addition. The probes exercise exact products and both overflow
paths. No numeric library outside the vendored providers is needed.

### Sampling the local implementation

The [copy driver](oracle/mutate.py) includes the changed module, its
dependencies and the tests that call it, directly or indirectly. It uses
the native development build with Lean and all checks enabled. The
[replay](oracle/replay.lsrk) uses explicit counters for nested records,
which let the shorter native join pass Lean's cutpoint checks.
The command in README.md applies to all 16 implementation files.

The previous seed-one sample used 40 changes in each of 15 modules and all 24
sites in types.lsrk. Every unchanged copy passed. Of the 624 changes,
47 initially survived. kmutate counted 577 nonzero exits, including four
timeouts inside the runner. Reapplying those four confirmed the timeout
in bake line 38, lex lines 184 and 191, and near line 40. Those changes
remain inconclusive. The other 573 nonzero exits can include compilation
refusals as well as execution failures.

New K probes cover exact decimal and tick limits, descriptor widths,
small output windows, malformed include graphs, maximum wire size,
terminal session states, usage, path charges, control fields, report
separators and edit errors. The replay of all 47 initial survivors used
the original seed and byte offsets against the archive. It found 32
result mismatches and eight ABI errors. The remaining seven changes were
equivalent at value 87, command 42, scene 113, parse 19, development 48
and lex 53 and 114. [The table](mutation-survivors.tsv) includes the
reason for each and retains explanations for earlier samples. The sample
is separate from the directed mutations in the normal full check.

## Independent review and follow-up

The reviewer confirmed the five complete files. See the
[audit response](AUDIT-RESPONSE.md) for the missing long-escape test,
the new successful-answer control in the integrated bindings and the
portable Wasm result hash. The changed lexer streams exercise a real
consumer that continued to pass when an experimental adapter discarded
the K result. This is separate from the negative control that raises an
ABI error. No alternate lexer remains in the integrated code.

A resident diagnostic now crosses as a row of five cumulative byte ends
and two coordinates. K validates the entire layout and UTF-8 before
producing any JSON. It quotes the file, identifier, path, message and
display text and emits decimal coordinates, labels, commas and brackets.
The Rust adapter still gathers these fields and invokes the integrated
Diagnostic display implementation for the final text. A second operation
takes encoded part bytes, the two digests and the projected values. It
writes the lowercase hexadecimal payload and zero-padded digest fields.
The mixed baker still selects the kind of part and supplies the digests.
The Rust comparison extracts the original array formatter and only the
formatting tail of baked from the pinned source. Every transport input
now also compares these two results. Probe cases cover every short output
length for representative replies, including the final closing byte.

The [seed-five sample](AUDIT-RESPONSE.md#additional-mutation-sample)
records the changes caught by the new tests, the equivalent edits and
two timed-out loops reproduced separately with an iteration limit.

## Timing and outstanding costs

The [paired run](oracle/bench-final.csv) uses the joined library.
For seven alternating pairs of 400,000 path operations the median time
was 47.667 ms in K and 106.241 ms in Rust. Median process peaks were
2,424,832 and 2,490,368 bytes respectively. Every checksum was 6,500,000.
The workload includes result allocation and one refusal in four calls.
The measurements reflect load on a shared machine.

The [optimized tests](oracle/measurements.json) use the mixed tool with
instrumented bindings. The times include the remaining Rust work.

```text
test checker_bars ... description: 7351 bytes, exported in 95.083µs, read in 35.25µs
Lantern Field's file: 69.291µs (bar 50 ms)
10,000 entities (527616 bytes): 20.798458ms (bar 150 ms); 1,250: 2.664708ms
test resident_times ... check of 5290 bytes, 40 rows: cold 149.302208ms, warm median 200.083µs, warm 95th 283.209µs
bake of 5290 bytes, 40 rows: cold 6.257916ms, warm median 1.23525ms, warm 95th 1.47625ms
```

## Runtime evidence

The joined library on compiler 91ed8193 had 1,695 Lean-approved sites
and 1,080 residual checks, including providers. Node ran 903 path
records on the 271,573-byte Wasm module. Optimized native, sanitized
native and Pilot each passed 72 tests with 9,991 records in 18 vector
files. All 64 directed mutations failed their applicable replay suites.
The generated native comparison covered one million inputs per
family across paths, lexer, grammar, structure, numbers, durations and
floats together, transport, colours, expansion budgets, controls, tuning
projections, command catalogs and nearest-name queries. Generated grammar
inputs also compare standalone identifier and key recognition.

The Rust control and integrated tests each passed 211 active cases.
Lantern Isle passed 11 and reached 19 K entries in its build dependency.
There is no ordinary game runtime dependency. The scene-text trace
contained 77 K bindings, including five from core content. Interrupting
each of the 77 separately made an otherwise passing test fail.
Changing a successful answer for each entry separately also failed a test. Of 213
cases including the separate measurements, 180 reached K directly
on named test threads, 14 via isolated worker or child runs and 2
in release measurements. The remaining 17 exercise independent metadata,
export, hash and Cargo behavior. st_default has vector evidence only.
st_is_ident, st_candidate and st_field_start run inside other K bodies.
The inventory in the receipt lists missing cases by Rust source file.
