# Scene text study

## Canonical paths

The first slice scans three kinds of step in one pass and writes only into
a window no larger than the input. The returned length publishes the prefix.
Every allowed character is ASCII. The decimal index ceiling is the 64-bit
Rust host's usize maximum even when the kernel runs in Wasm. A 32-bit
native tool would need a different bound. The emitter preserves a single
zero after discarding leading zeros. K now selects spans in each file and constructs the edited text. Rust iterates files and checks the candidate.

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
remaining budget is insufficient. The adapter stops pulling when K refuses
and holds the last winning string by reference. This matters for path
iterators that can contain a million entries. Rust still supplies the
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
look output requests in order. The adapter still handles I/O errors, staging
details and the early publication development seed. The resident interface
returns cumulative frame ends after validating the entire header. Payload UTF-8
is checked independently for each field. The description envelope and look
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
their original sources. One earlier look_build run also hit Cargo's own
libshared_picture.rlib removal race. Subsequent runs used the same
unmodified test.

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

All 16 implementation files had a sampled kmutate pass during development.
The initial sweeps covered 40 faults apiece for parse, edit, lex, near and
value, and four apiece elsewhere. Of 244 samples, 219 were refused, three
timed out and 22 survived. Timeouts were changed loops in near, lex and
the bake walk. They are inconclusive. Six equivalent changes are explained
in [the survivor table](mutation-survivors.tsv). Added probes cover
short lexer destinations, invalid digits and storage, candidate budget and
allocation, unused edges, invalid diagnostic or default UTF-8, name length
and overlapping chain groups. These were evolving source snapshots. The
sampled sweep was not exhaustive or repeated in full after later edits.
The separate named mutations in the receipt run on the checked-in code.

## Timing and outstanding costs

The [second path run](oracle/bench-final.csv) uses the final joined
library. The [release tests](oracle/measurements.json) measure the
integrated mixed checker. They include scratch binding instrumentation.
A new resident process paid 228 ms for its first check and 57 ms for its
first bake. Warm medians were about 201 and 852 microseconds. The generated
10,000-entity check took 18.65 ms against its 150 ms bar. No comparison
of whole-checker speed with a matched unmodified Rust binary was made.
The full tool still allocates Rust descriptions, token and tree projections,
a second packed graph for sizing, and candidate publication buffers.

For the second seven pairs the medians over 400,000 path operations were
25.907 ms in K and 69.613 ms in Rust. Median process peaks were 2,392,064
and 2,408,448 bytes, respectively. All 14 checksums equaled 6,500,000.
Both timings rose from the initial run. Other jobs were running on the
machine and the linked program grew, so the cause is unresolved.

## Verification at the final source hash

The ten vector files contain 8,686 records in total. Native optimized,
sanitized and Pilot runs passed 22 tests. All 36 directed mutations failed
their checks. The native oracle additionally exercised one million inputs
in each of seven families covering paths, lexer, grammar, description
graphs, numbers, durations and floats together, and transport. Generated
checks and vector replay exercise different populations.

The Rust control and mixed run each passed 211 active tests. Lantern Isle
passed 11. Its 15 K entries came from building game data. It has a build
dependency and no ordinary runtime edge on the crate. The mixed scene-text
suite reached 46 distinct bindings including three from core content.
The bypass experiment rejected all 46 individual interruptions. Internal
identifier validation runs in the grammar, though no case required a
separate call to the exported st_is_ident wrapper. The default-rendering
entry has differential evidence only.

Lean approved 1,205 of 2,125 sites in the joined native library. The other
920 sites retain runtime checks. Node replayed all 903 path records with
the 239,779-byte Wasm module. These counts include joined provider code.

## Follow-up on the sampled survivors

Six of the 22 survivors have the equivalences in the table. I reapplied
the other 16 to the final implementation using the short probes and,
for the path limit and four-name cycle chain, their vector families.
Trying each possible position of repeated operators gave 18 distinct
changes. The first pass rejected 17. The remaining change combined the
identifier and message validity checks with AND in st_diagnostic. An
invalid file name still failed before either check. I added independent
bad UTF-8 for all seven fields. Both positions on that line now fail
test_st_bad_diagnostic. A fresh three-arm replay passed all 22 tests
after strengthening this probe. The implementation, vectors and adapter
were unchanged from the full run. The three original timed-out mutations
are still inconclusive.
