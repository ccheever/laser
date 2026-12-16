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
[audit response](AUDIT-RESPONSE-6.md) for the missing long-escape test,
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

The [seed-five sample](AUDIT-RESPONSE-6.md#additional-mutation-sample)
records the changes caught by the new tests, the equivalent edits and
two timed-out loops reproduced separately with an iteration limit.

## Update 6

The synchronized provider tree was 549c1a092f. Four vendored game
files had changed upstream. The first equality check stopped at disk.lsrk.
I replaced all four with the corresponding upstream files before taking
the baseline. The five prior base modules matched. The later table and
order imports also come from base revision 007, unchanged.

The prior implementation under compiler
335a4d4504eec71fe52b2eec6c4cfcbad0c7b039 passed the whole check before
the new work. It had 1,695 approved sites and 1,080 residual checks.
Wasm was 271,573 bytes and matched 903 paths. The comparison generated
13 million inputs, replayed 9,991 records in 18 files across 72 tests
per engine and refused 64 directed changes. The stock, dependent and
release counts were 211, 11 and 2. All 77 entries failed both controls.
The [earlier audit response](AUDIT-RESPONSE-6.md) belongs to that implementation.

### Ownership and limits

* The three-file import probe accepted shared scalar records, borrowed
  record slices and a precondition in both native and Wasm builds.
  [StKey](index.lsrk) carries ranges in a byte pool and two numeric sort
  keys. The heap order has the input position as its final tie breaker.
  Lower and upper bounds locate equal ranges. The ABI join checks direct
  imports against earlier declarations and includes each definition once.
  The full library still builds as a single joined module.
* The scene checker now uses a K arena of collision chains. A rejected
  declaration does not acquire the name. A row can own a spelling even
  when its ID clashes. The expanded-path namespace retains the first ID.
  K orders files, faults and assets. Rust still creates entity and part
  payloads, checks references and resolves components.
* The value checker uses the same key type to bind written fields and
  report repeated, missing or unknown names. The table baker ranks FNV
  keys, computes both permutations and offsets, and writes values in K.
  The description indexes use the base table, offsets into one byte pool
  and searches of sorted row permutations. The public description, input
  trees, checked values and final bundle remain Rust types. Direct external
  mutations of these types prevent treating a stale projection as the
  current value.
* Directory enumeration and inspection use tagged requests. Inspection
  skips an unknown row when showing values and short circuits equality
  when either lookup or checking fails. K charges work through StWork and
  drives splice, check and bake through st_change_next. StDisplay and
  StProperty rows describe reflected graphs. K walks them with a stack,
  emits the shape JSON, and skips hint wrappers. The mixed implementation
  still projects the whole graph per shape and retries with larger output
  buffers. A large description with many small fields can be costly.
* The remaining stand-ins are projections of authoring data, Checked
  values, scene bundle payloads and asset preparation. The provider code
  in this checkout does not supply the corresponding complete Rust-facing
  codecs and transaction. The mixed tool still uses core's Reader, the
  scene encoder and the asset-bake preparation API. Resident sessions
  keep an owned Desc and the current byte buffer in Rust. OS calls include
  std::fs directory, read, lock, write and rename operations and std::io
  buffered input, output and flush. The CLI process uses std::env and
  ExitCode. See [coverage.csv](coverage.csv) for each remaining owner.

The new [key comparison](oracle/keyed.rs) uses the pinned grammar,
FNV, standard Rust maps and stable tuple sorting, plus reference code
for key ownership, slot placement and table bytes. It samples empty
through twelve-row inputs and saves 144 ten-row cases. The graph check
also compares the original recursive Rust shape formatter for every
root of each accepted generated description. Inspection checks ordered
visits and the first failure on either side against Rust iterator
semantics. Some of these are models of private logic. They supplement
the original suites and do not establish full-file equality. No new
floating-point parameters were added. Type names for floats are strings.
The arithmetic already checked by bits and the limits on its coverage
are described above. Rotation math remains in Rust.

The positive control for a baked table revealed that changing its first
value byte did not fail a stock assertion. The work tests accept two zero
counts for a metric. The [additional consumer](oracle/adapter/baked_columns.rs)
checks those bytes, nonzero work, and the declared shape returned by
the resident protocol. It lives only in the scratch tree while it runs.
The harness requires a clean result, then a failed substitution for each
of these three entries. Its positive result is recorded separately. All
original test files, test counts and bypass requirements are unchanged.
The edit request control substitutes a refusal after successful checking.
Switching to another successful answer did not refute the stock test.

### Per-file mutation samples

The first ten rows used seed 6 on 335a4d4504eec71fe52b2eec6c4cfcbad0c7b039.
The last seven retain the seed 5 sample on
91ed8193ec878057442a32463ff2c33e4a7b57be. The columns show nonzero
exits excluding runner timeouts, changes passing the sampled tests, and
timeouts. Compilation refusals can contribute to nonzero exits. The
earlier sample is shown before its follow-up probes.

| File | Seed | Nonzero | Passed | Timeout |
|---|---:|---:|---:|---:|
| index | 6 | 36 | 4 | 0 |
| scene | 6 | 40 | 0 | 0 |
| value | 6 | 40 | 0 | 0 |
| bake | 6 | 38 | 2 | 0 |
| command | 6 | 40 | 0 | 0 |
| desc | 6 | 40 | 0 | 0 |
| lib | 6 | 40 | 0 | 0 |
| resident | 6 | 39 | 1 | 0 |
| describe | 6 | 40 | 0 | 0 |
| inspect | 6 | 39 | 1 | 0 |
| types | 5 | 24 | 0 | 0 |
| parse | 5 | 39 | 1 | 0 |
| edit | 5 | 40 | 0 | 0 |
| lex | 5 | 36 | 4 | 0 |
| near | 5 | 39 | 1 | 0 |
| grammar | 5 | 34 | 5 | 1 |
| development | 5 | 39 | 1 | 0 |

The ten new samples produced 392 nonzero exits, eight equivalent changes
and no final timeout. See [the equivalences](mutation-survivors.tsv).
During development, removing the hint ordering guard at describe line
168 caused a self-reference to loop. A forward reference to an in-bounds
leaf now tests the same guard first. The exact change fails boundary
check 5 and also runs as a directed mutation. Other additions test radix
36, short buffers, equal keys and IDs, a limited traversal arena, trailing
colons, exact shape bytes and zero and decimal indices. The seven earlier
samples account for 251 ordinary exits, 12 initial survivors and the one
grammar loop timeout. The [earlier follow-up](AUDIT-RESPONSE-6.md#additional-mutation-sample)
documents the bounded experiment and the strengthened probes.

To repeat one changed module in the crate directory, use its stem in
both positions.

```sh
kmutate describe.lsrk --root . --run 'python3 -B oracle/mutate.py describe' --seed 6 --jobs 2 --timeout 65
```

I separately compiled the additional consumer against Cargo's unmodified
scene-text test dependencies. Its one positive case passed on Rust alone
and in the mixed tool.

### Update 6 timing and outstanding costs

The paired run at b683e9d7a6 used the joined library.
Seven alternating pairs each ran 400,000 path operations. Each process
returned checksum 6,500,000. The workload includes result allocation and
one refusal in four calls. These are measurements on a shared machine.

| Engine | Median time in ms | Median peak process bytes |
|---|---:|---:|
| K | 21.326 | 2,375,680 |
| Rust | 63.000 | 2,506,752 |

The release measurements at b683e9d7a6 used the mixed tool
with instrumented bindings. These times include the remaining Rust work.

```text
test checker_bars ... description: 7351 bytes, exported in 98.291µs, read in 30.791µs
Lantern Field's file: 65.5µs (bar 50 ms)
10,000 entities (527616 bytes): 23.88675ms (bar 150 ms); 1,250: 2.6595ms
test resident_times ... check of 5290 bytes, 40 rows: cold 177.964833ms, warm median 238µs, warm 95th 468.666µs
bake of 5290 bytes, 40 rows: cold 70.246958ms, warm median 1.167666ms, warm 95th 1.777458ms
```

### Update 6 runtime evidence

The joined library had 1,946 approved sites and 1,260 residual checks
including providers. The 296,268-byte Wasm module matched all 903 path
answers under Node. The regenerated 19 vector files matched the committed
10,135 records byte for byte. Optimized native, sanitized native and Pilot
each passed 89 tests. All 77 directed changes failed an applicable test.
No fuel was exhausted. All 96 failed assertions on the changed programs returned matching values across the three engines.

The generated comparisons covered 14 million inputs across paths,
lexing, grammar, structures, numbers, durations and floats together,
transport, colours, expansions, controls, tuning projections, command
catalogs, nearest-name queries and keyed rows. The existing families
now include extra comparisons without counting the same input twice.

The unmodified Rust control and integrated tests each passed 211 cases.
Lantern Isle passed 11 and reached 25 bindings through its build
dependency. It is the available build consumer. There is no ordinary
game runtime dependent. Both ignored measurements passed separately
in release mode. Each of 89 traced scene-text bindings had one failure
on bypass and one on a changed successful result. Coverage assigns no
test credit to the supplemental consumer. The inventory records missing
cases by source file. Of 213 cases, 180 reached K on a named thread, 14 in isolated runs and two during release measurements. The other 17 exercise core, export, hash or Cargo behavior. At that revision st_default had vector evidence only. st_is_ident,
st_candidate and st_field_start run within other K bodies.

## Update 7

The [second audit response](AUDIT-RESPONSE-7.md) describes the two
reproduced panics and the fixes for F1 through F5. The integration base
was aa4e82d684. The implementation and check ran from 4b59ac8dd4.
The compiler was 3214567e49a7c269f30b969994aa3e2fde1541a2.
The joined source had SHA-256
`e810ac7594c2bb3265534d61acb267662f242f0df1dd1ceba53864e59ed6beee`.
The native Lean build approved 1,966 of 3,223 sites including providers.
The remaining 1,257 sites retain checks. Node compared all 903 Wasm
path answers. The module occupied 297,668 bytes on this arm64 Mac.

### Large inputs and replay

The adapter can retry output capacity and extend input lookahead
independently. A page stops at a lexical boundary after a goal of 65,536
bytes. The largest tested file contained 65,536 full lines of comments
and the single byte x. Each line was two slashes, 16,383 compass scalars,
a lowercase a and a newline. Rust and the adapter both returned a word
at line 65,537, column 1 with byte span [4,294,967,296, 4,294,967,297),
a synthesized newline and End. Neither gave a fault. The test consumed
8,592,998,400 peak resident bytes in a standalone run. The
[optional comparison](oracle/limits/over4g.py) repeats it with the actual
Rust source and production adapter. The default check uses the three
[run-length cases](oracle/lex_limits.tsv) and the forced small pages.
All four large inputs are distinct from the 10,135 saved records in 19
hexadecimal vector files.

The clean record run regenerated every hex file byte for byte. The full
check compared the same outputs. In both runs the v2 report lists
94 tests in one complete entry on optimized native, sanitized native
and Pilot. No entry errors or exhausted fuel were reported.

### Generated outcomes and faults

The 15 seeded families produced a million inputs each. The new draft
splice family used initial state 0xe42195a731 and rotated through the
ordinary mode, FieldAnywhere, InsertBare, SpanShort and NulIgnored.
The run produced 133,813 writes, including 43,793 insertions and 90,020
replacements. Of these writes 26,834 targeted the second file. Refusals
broke down as follows.

| Path | Value | Missing | LeftOut | Grows | Variant | Step |
|---:|---:|---:|---:|---:|---:|---:|
| 181,496 | 355,450 | 156,123 | 46,431 | 18,817 | 36,103 | 71,767 |

The small-page lexer comparison runs on the same generated inputs as
the single-window comparison and adds no inputs to the total.

The [directed native run](oracle/seeded.json) refused 82 changes with
a named witness for each one. It shares unchanged declarations and
duplicates the modified function and affected callers. It first checks
the original path on the same data. The mutation run uses the first
wrong answer as a witness. The three-arm totals above apply to clean K.
The input hashes permit reuse of this result on identical inputs.
The [separate sample](AUDIT-RESPONSE-7.md#additional-mutations) on seed 7
covered lex, grammar and edit. The other fourteen files keep their
earlier sample and corresponding compiler pin in the Update 6 table.

### Integration and measurements

The [run receipt](evidence.json) records 211 passes and two ignored
measurements for the stock scene-text suite through K. The unmodified
Rust control had the same result. Lantern Isle passed 11 cases and its
build reached 25 entries. The two ignored cases passed in release mode
on the first attempt. The inventory maps 196 of 213 cases to K. This
includes the 14 isolated worker or process cases and both measurements.

The stock scene-text trace reached 90 bindings. The three supplemental
unit cases passed on both the original and mixed crate. Two bindings,
st_default and st_is_ident, appeared only in that additional trace.
The changed and blocked st_lex_page checks used the third supplemental
case. The additional table consumer also passed. Every one of the 92
bindings had an observed refusal for an early return and a test failure
for a substituted answer. These counts exclude internal K calls.

Seven [alternating pairs](oracle/bench-final.csv) of 400,000 canonical
path operations each gave checksum 6,500,000. One quarter of calls
were refusals. The table shows medians including result allocation.
The process memory figures cover the whole executable.

| Engine | Time in ms | Peak resident bytes |
|---|---:|---:|
| K | 22.836166 | 2,424,832 |
| Rust | 67.020000 | 2,457,600 |

The [mixed release run](oracle/measurements.json) measured 68.875 µs
for the field file, 2.580292 ms for 1,250 entities and 27.835458 ms
for 10,000. The resident warm median was 223 µs for checking and
1.289458 ms for baking. These timings include Rust work. The one-minute
load average at the end of the command was 149.76. Contention varies
and these figures describe this machine and run only.

## Third audit and the description controls

[Round three](AUDIT-RESPONSE.md) covers the sibling refresh and parser
limit at 370d749233. The baseline receipt for that run is in e375cddc60.
The implementation at 3dec0da205 extends the partial describe.rs
row. Commit 22f9e9aef8 adds a separate witness for resident::q after
the new K implementation displaced its last stock Rust caller. The earlier run counts in this file refer to the named revisions.
The current receipts below refer to the extension.

### Traversal and formatting

The original visitor entered a field, parsed its effective value, walked
its children, then printed the parent. K now chooses these operations
using an editable StTraversal and a slice of StControlLevel records.
It tracks the next index and count in each frame and carries the
conjunction of all ancestor source flags. For a defaulted parent whose
text contains an explicit child, the child has a value but no written
source. The private inherited_controls case tests this distinction,
a written child under a hidden root and a visible written child.

The adapter lends the stack, holds pending text and parsed ranges,
projects reflection rows, looks up tools, decodes numeric and composite
defaults, selects effective text and calls the mixed parser. A complete
control, its string packet and the descriptor projection must fit u32
loans. Oversized packets can still fail in the Rust adapter. The
describe.rs row remains partial. Only the stock tests contribute to
its runtime coverage.

The formatter renders numeric extents and steps using the vendored
number formatter with the Rust display convention. Labels are JSON
strings or null. The genmeta comparison uses seed 0x543f8db, three
independent floating-point inputs per row and all eight combinations
of extent, step and name rendering. Every fifth case uses generated
IEEE bits. The remaining cases draw from signed zeros, subnormals,
finite extrema, infinities and NaN. Nonfinite values here test rendering
of a supplied description. They do not change the scene number grammar.
The comparison checks the original hints function, name or field joins
and the original enclosing object. All one million cases matched.
There are 160 saved rows in [meta.hex](oracle/meta.hex).

The separate [recursive model](oracle/limits/traversal.rs) made
429,491,056 member visits on a million synthetic trees to depth 33.
It checked selection, child requests, return order, sibling indexes,
source propagation and root termination, reusing dirty storage on
each new root. This stress test is independent of the Rust text oracle
and adds no rows to the normal generated count.

The [large lexer comparison](oracle/limits/over4g.py) ran on the same
K-only build. Rust and the adapter agreed on all three tokens and no
faults, including the 4,294,967,296 start offset. Peak resident memory
for the separate run was 8,593,014,784 bytes.

### Mutation coverage

The new controls.lsrk was the only changed implementation file.
[Seed 8](oracle/samples-8/inputs.json) records the compiler pin, command,
70 input hashes and [the raw sample](oracle/samples-8/controls.tsv).
The fast native replay refused 39 of 40 faults. The remaining fault
at line 31 replaced the phase-3 guard by true. The old invalid phase
probe happened to use an exhausted frame, which failed on a second
guard regardless of phase. Both stages accepted the fault.

Commit 3dec0da205 starts that probe on a live member, checks refusal
without cursor movement, then finishes the same member with phase 3.
The exact change now fails the first boundary check. The paired
directed suite includes it, the propagation of source across an
unwritten edge and a valid empty fragment. The first two fail
test_st_field_next and the third fails st_meta. No new equivalence
was needed. Older per-file samples retain their original pins above.
The samples mode reports the extra test in oracle/transport.lsrk as
a change since seed 8. It also reports the older seed 7 differences.
Neither table supplies credit to the current directed run.

### Evidence for the extended implementation

The full check ran unedited in a new local clone of 22f9e9aef8 on
macOS arm64 with K 3214567e49a7c269f30b969994aa3e2fde1541a2 and
rustc 1.100.1. The native build approved 2,035 of 3,296 sites, including
providers, with 1,261 residual. The K-only run with RUST_TREE unset and
the separate record run produced the same joined source. Its SHA-256 is
`29934041a5154e90eee2987ad74c8395b2b08d31f5bf629bf542e3f22dfdecc3`.
The Wasm module on this host occupied 301,460 bytes. All 903 returned
paths matched the reference lengths and bytes.

The separate record run at 3dec0da205 regenerated 10,295 rows in 20
files. The five private integration tests are independent of this
corpus. Both full and record runs passed 97 tests across optimized
native, sanitized native and Pilot. The 16 generated families exercised
16 million inputs. The [paired mutation run](oracle/seeded.json)
executed all 85 faults and produced the same results as a standalone
run. The supplemental iterator and lexer stress tests above are
excluded from all those counts.

The initial extended check reached both suites but stopped on the
missing st_quote call. The previous Rust formatter used resident::q
directly. The new K formatter quotes labels inside K. A private test now
calls the original resident::opt and q entry points and exercises growth
on control characters. The adapter grows output on an explicit short
write and caps the loan at u32::MAX. All five private tests ran on
both sides. The required-entry gate still checks every binding.

The [full receipt](evidence.json) records 211 passing scene-text tests
and two ignored measurements. The unchanged Rust control had the same
counts on rerun. Lantern Isle passed 11 cases and reached 25 entries.
Of the 213 stock scene-text cases, 196 reached K, including 14 isolated
workers or subprocesses and both release cases. The stock trace reached
93 bindings. Three more came from the private cases. All 96 had both a
failed block and a failed answer substitution. The separate baked table
consumer also passed. The receipt counts all 42 Rust files and 14,192
lines. The 17 untraced cases are identified in its inventory.

Both [release tests](oracle/measurements.json) passed on the first trial.
Lantern Field took 73.375 µs, 1,250 entities took 3.9325 ms and 10,000
took 26.904958 ms. The resident warm median was 219.125 µs for checking
and 1.235042 ms for baking. These are mixed-build measurements. The
one-minute load average was 90.17 at the end of the run.

The [path benchmark](oracle/bench-final.csv) used seven alternating
pairs of 400,000 operations. Each returned checksum 6,500,000.
Medians include allocation and the process memory figure covers the
entire executable.

| Engine | Time in ms | Peak resident bytes |
|---|---:|---:|
| K | 21.173833 | 2,408,448 |
| Rust | 65.110959 | 2,490,368 |
