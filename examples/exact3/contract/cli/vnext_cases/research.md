# Fixture replay findings

The first six LLP 1259 tests called compile 20 times. The original
contract library returned the plans and diagnostics in the vector file.
Each input independently went through the contract-syntax scanner in K.
All five fields of each token matched under native optimization, forced
checks with sanitizers and Pilot. A separate refusal case covers missing
storage, malformed text and bad expectations. No compiler result is
credited to this lexical comparison.

Source order follows the syntax owner's shared declarations, grammar
table, text helpers and raw scanner, then scan.lsrk, window.lsrk and the vector tests.
The owners' K files under vendor are unchanged. Base snapshot 007
supplies UTF-8 validation and digit classification via sibling imports.
The syntax fragments use two-space indentation and private record types,
so they share a module. The generated Rust bindings stay in scratch.

## Runner observations and repairs

The K view helper accepts the runner's ordered IDs and returns the first
one, preserving the entire unsigned range. A missing lookup is distinct.
The text helper receives the property on the selected node followed by
its direct children's properties. The kernel still supplies that list.
K distinguishes absent and empty text, validates UTF-8 and copies the
selected bytes into a borrowed destination. The capture includes 53 text
reads, ten view lookups and four supplemental unavailable-source results.
A separate K check varies range order, destination size and invalid fields.

The test copy recorded eight individual passes from six check-and-fix
calls. Each pass begins with a new Rust report, including its exact
revision, applicability and byte ranges. The local K stand-in in
repairs.lsrk selects machine edits, verifies the original SHA-256
revision using base 007, applies ordered single-file replacements and
returns a count and the new length. Across all passes the oracle applied
ten edits. It rejects malformed or overlapping
ranges and never publishes the scratch buffer on failure. The actual
files are written by the Rust oracle. Sorting, deduplication, multi-file
transactions, suggestion synthesis and the decision to recheck still
belong to edits. The caller checks every recorded output and reports the
two-step repair separately. The check for a short prefix initially let
an off-by-one mutation pass. An exact-fit empty insertion now detects it.

## Bringing the fixtures together

The harness observes 30 original tests and two supplemental probes in
a scratch copy. The pinned Cargo library answers each call. The probes
exercise 24 seeded sources, four unavailable-source names and 19
observations from beyond early stock panics. The capture includes
encoded plans, diagnostics, warnings, preview and why data, public CST
children, runner property bytes and both sides of repairs. All 561 rows
are retained. The 494 source observations have 325 distinct byte strings.
Only the raw scan replay shares identical source bytes. Paths and unique
temporary directory suffixes are normalized. Independent consecutive
CST calls are sorted by source to remove filesystem enumeration order.
No diagnostic list, token stream or child list is sorted.

The shared CliCompileError layout is a direct sibling import. The
compile_call and diagnostics bodies are joined in the test module
because they lend mutable arenas. The test join limits the exported
functions to test calls. All 189 checks exercise dispatch, a recorded
completion or ordered diagnostic storage. A successful initial parse
does not predict whether a later stage rejects the source. The two
all-errors calls return 5 and 25 diagnostics. A source with warnings
does not use the path-only compile kind. Rust still chooses the warnings.

The syntax group's query code accepts public trees without a second
grammar implementation. The join adds lex/lib, cursor/cst_build and
cursor/cst after the scanner, plus the number and fields files from
base 007. Each original CST child is recorded as an open, leaf or close
event. A leaf borrows the matching source span after the oracle verifies
its bytes. K reconstructs the text and compares the node and leaf counts,
balance and midpoint lookup with Rust. The 259 trees contain 15,132
nodes and 253,544 leaves. Three trees are unbalanced. These are queries
on Rust trees. Grammar event production is still outside the fixture.
The code under vendor remains byte-identical to its producers.

The differential tests include 69 fixture checks, 10 repair checks,
189 shared report checks, 329 scanner checks and 259 tree queries.
All 325 distinct sources run through the original scanner and a second
time through K in two-token pages. The native generator starts at seed
0x122312591261. Its first million inputs are unchanged. Ten nested
templates and ten long sources exercise stack retries and page boundaries.
The two scanner paths agreed with Rust on 6,894,446 tokens. The 21,740
invalid sources use Rust UTF-8 validation because scan_raw takes a string.

## Audit changes

The original adapter allocated five words for every input byte. Its
output loan would have exceeded the ABI at 858,993,460 bytes even for
a single identifier. The replacement lends up to 4,096 tokens at once.
K advances the original source cursor and retains line, column and the
index flag across pages. A full stack returns the completed prefix and
leaves the next token unconsumed. The adapter grows the stack only as far
as the source length and retries. A continuation belongs to the same
immutable, validated snapshot. It cannot be used with a different input.

Tests use a short stack, a short page, mid-scalar restart, invalid UTF-8,
and positions next to the u32 limit. The Rust adapter checks the source
length before allocation and converts the K position overflow refusal to
a panic. The binding covers a single source of at most u32::MAX bytes.
The test uses synthetic near-limit cursors and does not allocate a 4 GiB
file. Rust's wider host strings and any release-mode position wrap beyond
this domain remain outside the comparison. No size or offset is silently
narrowed by the adapter. The property, availability and repair tests
also check exact fit, one byte short and competing refusal reasons.

The native comparison runs a million cases for each of view_id, text_of,
EmptySource.query, single-file edit application and public CST queries.
The fixture oracle uses unmodified Rust helper bodies with a small model
of the runner's property interface. The repair oracle uses the original
private apply_replacements body and the public sha256_revision function.
It supplies ordered, disjoint edits and checks stale revision precedence
separately. These results do not cover unsorted or overlapping suggestions.
The tree generator compares the public Rust methods on nested child lists
including offsets above 2^32. JSON serialization remains in the Rust
oracle. There is no serde derive in the adapter.

The three historical unchecked invariants attributed to this crate were
in vendored route code. This group has no route copy or local floating
point arithmetic. The updated record support did not remove the need for
compiler results or for an actual file transaction. Local scan position
and all repair output decisions stay in K.

## Evidence limits and missed faults

The Rust workspace wrapper redirects only the contract-syntax library
source to scratch. The original test binaries are built from unchanged
test files. The generated ABI lives in its own library to preserve the
syntax crate's unsafe-code restriction. A deliberately changed K scanner
returns Number for an identifier. Bypassing the call or ignoring its
result both make the probe fail. The check also looks for the K symbol
in the actual integration binaries and checks that stock builds lack it.
This proves linkage and tests the adapter in isolation. It cannot prove
that every dependent assertion exercises a particular K operation.

The mutation sweep uses two workers and at most 40 changes per local K
file. The fast stage uses only this module's committed vector replay and
refusals. The scanner fast stage takes two short inputs. Any survivors
also face all 325 recorded sources. Each ledger header contains the
compiler pin, commands and SHA-256 digests of both joined programs split
around the subject, the subject itself, the base files and the sweep script.
The joined programs include test code, vectors and vendored syntax code.
The normal check compares these hashes before accepting a ledger. A mutation changing the
scanner loop divisor from four to five originally survived. A one-token
input with a wrong final column now exposes it. The remaining survivor
changes a failure return after a fixed-size digest. See the equivalence
argument in mutation-survivors.tsv. The dependency owners maintain the
mutation evidence for the shared modules.

The stock and scanner-linked vNext suites fail on the same four tests.
The nine selected it tests and the 19 exact-agent-mcp tests pass in
both runs. See NOTES.md for the errors and missing producers. Running
the entire contract package through K must wait for the driver and
edits joins. The scanner comparison alone cannot establish rung 3.

## Timing and memory

`./check.sh bench` runs 100,000 projections of ordered text fields
per sample. The two optimized implementations have the same borrowed
UTF-8 input and 32-byte output storage. The benchmark checks result
bytes and count, warms up once and rotates Rust, K through its ABI and
a second Rust measurement. Across nine samples the medians in
oracle/bench.csv were 2,613,292 ns, 5,327,833 ns and 2,721,417 ns
respectively. K took 2.04 times the first Rust median. The measurement
includes the ABI cost and ran on a shared machine. It excludes the
runner's lookup, String allocation and the compiler. Neither measured
kernel requires heap storage. Separate fresh process runs recorded
2,064,384 bytes for Rust and 2,048,000 bytes for K via wait4. That process
measurement includes startup and cannot resolve small storage differences.

The Darwin linker, edit-parameter syntax and Wasm arena boundary all
required adjustments. The check uses the system linker on Darwin,
marks each mutable slice separately and keeps arena borrowers inside
the test module. Compiler details and diagnostics are in the lane's
BLOCKERS.md.
