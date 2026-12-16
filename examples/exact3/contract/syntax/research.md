# Contract syntax observations

[observed] The first slice runs the unit checks extracted from
`llp1223_single_lexer_brace_newlines` and 1,022 comparisons including
empty, malformed suffixes and seeded words. All passed after replacing
a variable needle to `eq_at`. Before that change all three test arms
returned false for the fixture. The emitted C used a zero-byte constant
needle. The lane blocker report contains the standalone failure. The
seeded px to zz mutation failed in all arms. Four Wasm queries matched.
Lean approved 6 of 10 sites, leaving four runtime checks. The compiler
requires `laser_` on exported Wasm symbols. The Rust oracle needs the
workspace toolchain and Cargo's actual dependency output paths.

[inferred] Keep a byte loop for nonliteral equality. No production
adoption follows from a table lookup. The baseline workload will be
full scans and tokenization of the same UTF-8 Contract source on each
side, with matching result checks, an untimed warmup, alternating
timed pairs, a repeated reference and peak live allocation measurements.

[observed] The pin's Rustdoc JSON (including private modules) identified
103 public structs, 45 public enums, 314 variants and 927 fields including
private fields of those types. K requires fieldless sum tags. Payload
records plus case tags compile together, including parser and expansion
scratch types. C rejected the Rust field name `default`, so K and C
keywords carry a trailing underscore. A test constructs an expression
payload and a token containing the corresponding occurrence. This does
not exercise parser construction or lifetime. Declaration-only rows
remain untouched for behavioral coverage.

[observed] Raw and logical benchmarks use apps/forma-starter/app.contract.
Time 2,000 calls including allocation and release, in alternating order
after a warm batch. Check row counts and expose produced storage to
black_box. Repeat Rust after every pair as a noise control. Report
microseconds per batch, median paired ratio and range. A separate
trace build counts requested heap bytes at peak and allocation calls
with allocate-copy-free growth. This excludes stack, alignment waste,
runtime pages and compiler memory. K gets new conservative backing loans
per call. This is a boundary measurement, including initialization
and validation. Rust receives a str.

[observed] Before the evidence rule change, raw tokenization matched all
548,751 rows in 4,163 sources on native and Wasm. Six tests passed with
140/219 sites approved in the library. One mutation initially survived
because the following token kept its column when a BOM changed category.
The added direct tag assertion killed it. All six seeds now fail.

[observed] Base had text and numbers at the merged snapshot identified by
`vendor/base/SNAPSHOT` (Git object name, no release number published here).
Copied both unchanged. K uses base_scalar, base_validate, base_emit,
base_digits and base_read_decimal. The original UTF-8 trial came from
the line break example. The local decimal copy has been removed. The
join expands indentation in scratch. Reading a record field directly
as a range bound failed Lean cutpoint checking in nine functions.
Hoisting bounds into locals cleared those failures. See the reproducer
in the lane's BLOCKERS.md. The first 113-vector full replay checked
only raw rows. The revised replay compares the public logical results,
including exact UTF-8, numeric bits and diagnostics.

## Lead group after the rule change

[observed] The artifacts are [the ledger](coverage.csv), [the driver](check.sh)
and [its evidence](evidence.json). On compiler dc92ac9b the import probe
reported `public record fields require a fixed-width integer` at
`cells: CsRange`. An integer-only CsSpan could now be declared in a
sibling. The same consumers also use CsRow, CsToken, sums, and calls
passing and returning records. This update removes no join or duplicate
declaration here. Keep the frozen schema once in the joined module.
The lane blocker report records the compiler probes and diagnostics.

[observed] Group one uses no exact-motion operations. Base number and
text are the only vendored helpers. The remaining helpers that Rust
would supply include explicit UTF-8 suffix handling, hex and decimal
fields, a reverse delimiter stack, string quoting, an iterative type
printer and the table of Debug escapes. A scratch Rust program enumerates
Unicode scalar values to derive that last table. K searches the constant
and emits the escapes. The driver regenerates and checks the constant
against the pinned toolchain. TypeExpr Display took 110 vectors,
including 96 seeded vocabularies, nested wrappers, empty parameter
lists and the legacy bare action. The checks use exact and one-byte-short
destinations. No tree producer is required for these checks.

[observed] The raw scanner uses complete rows in caller loans. Logical
tokens, raw links, UTF-8 payloads, recovery and 20 ordered refusals
are K state. On public failure K compacts messages and suppresses recovered
tokens. A storage refusal publishes zero rows and restores logical credit.
A retry can overwrite the same arrays. The type printer follows child
IDs strictly smaller than the parent, validating each used cell range.
Its private output can be dirty after refusal. Callers must discard it.
These choices avoid a recursive C stack and a host allocator in K.
Rust retains the backup arrays, test capture, collections returned to
Rust clients, and every non-lexical consumer in integration.

[observed] The capture copy adds only logging at scan and tokenize
boundaries. Original uninstrumented Rust linked into the vector writer
supplies public answers. The test corpus includes repeated parse and
format passes, generated apps, CST and normalization inputs. Sorting
and deduplicating by bytes, starting line, column and source identity
preserves the effects of embedded source ranges. A separate raw pass
starts at line one. The two stack tests in tests/extents.rs used
anonymous threads with inputs of 68,117 and 535,990 bytes. Four inline
tests start from constructed ASTs, so their file stays untouched.
The 93 cases included by tests/it/main.rs are counted once. Logging
cannot observe private raw indices or partially recovered token rows
through the public Rust API. K-only tests and mixed-language CST and
parser assertions exercise those paths. The original Rust tests were
never edited.

[observed] The focused replay has individual cases from every named
lexer producer. It keeps short jobs practical while checking mutations.
The full vector sweep uses a separate driver sorted by result size,
with a fresh fixed array budget per shard and one test per bounded
group of vectors. The largest single source needed about 151 seconds
in an isolated three-arm trial. The suite compares every raw word,
coordinate, public token field, numeric bit pattern, error and text byte.
There is no hash comparison in place of exact payloads. Extra ABI
checks cover ordered dictionaries, lookup and first-error behavior.

### Failures during development

- The original suffix and C-keyword probes, arena build and failed
  Lean range proofs have their full diagnostics in the lane blocker
  report. The initial BOM mutation survived until the raw tag was
  checked directly.
- A focused retry initially printed
  ``FAIL test_cs_vector_20: pilot=Ok(0) arm1=`test_cs_vector_20 0 0` arm2=`test_cs_vector_20 0 0``
  and `39/40 passed`. That fixture produced 278 tokens. The focused
  buffer of 3,000 words held 272. Raised it to 4,096 words and derived
  separate capacities from each full shard.
- The adapter first hit `missing documentation` under the crate's
  documentation lint. After adding docs it hit
  `error[E0463]: can't find crate for contract_syntax` when linking
  the integration tests. Passing the generated binding's directory as
  a dependency search path fixed transitive resolution. The scratch
  adapter replaces the lexer bodies and rebuilds public constants from
  K ROM. Test code and the dependency remain stock.
- The first expanded mutation script raised
  `AssertionError: r.count=0\n  if first:` on its final source anchor.
  It had encoded a literal backslash in place of the newline. Fixed
  the anchor and reran the retained and new seeds. Every mutation
  must fail its target test family. A compile failure is insufficient.

[inferred] The ledger remains partial for lib.rs. Its public surface
contains exports from the unported groups. In particular the unmodified
Rust parser and tree APIs still supply those symbols. The K root code
also lacks integration evidence for replacing the Rust const span
constructors or printing Rust-owned trees. A span hash produces the
coordinate words in Rust order for a caller's hasher. Private expression
IDs do not enter that tuple. The split-unit helper expects a scanner
UnitNumber. Outside that domain Rust can panic if the last nonletter
is multibyte and slicing splits the scalar. K refuses this case.
The explicit loans, portable u32 indexing and checked positions can
also refuse where Rust would overflow or fail an allocation. None
of the timing observations justifies a shipping replacement.

## Single baseline after the rule change

[observed] Ran ./check.sh bench once on the pinned lane using
apps/forma-starter/app.contract (900 bytes, 158 tokens). The pair
columns are microseconds per 2,000 calls. The trace build recorded
25,070 peak requested heap bytes in 85 allocations for Rust and
189,228 bytes in four allocations for K's driver. The K library used
no heap of its own. The fixed error buffer and temporary values on the
machine stack are excluded from the allocator totals. Three other
lane-local processes were running full parity shards on this shared
machine. The Rust control moved sharply in sample 4.

```csv
workload,sample,rust_us,k_us,repeat_rust_us
forma-starter/lex,0,12134,23344,12139
forma-starter/lex,1,12206,23339,12168
forma-starter/lex,2,12197,23425,12142
forma-starter/lex,3,12205,23403,12184
forma-starter/lex,4,13342,34093,20153
forma-starter/lex,5,19906,36973,19594
forma-starter/lex,6,19886,35931,18391
forma-starter/lex,7,19050,32472,19350
forma-starter/lex,8,19656,34102,20263
```

[observed] The median paired K/Rust ratio was 1.91
with range 1.70 to 2.56. The adapter's pessimistic token
loan alone reserves 158,532 bytes. K was slower on every pair and
the boundary used more peak heap despite fewer allocations.

[inferred] Reusing document storage and charging against measured
high-water marks could reduce backing costs in a later integration.
These single-workload samples do not predict end-to-end parsing speed.

[observed] The shared WORKAROUNDS.md arrived while the corpus ran.
A scan of the joined module found 336 distinct declarations with
no duplicates and no unresolved calls outside the known builtins.
The evidence writer checks both conditions. No variable-needle eq_at,
signed i64 slices, arena loans or f32 constants remained. The slow
Pilot sweep agrees with entry 13 about repeated slice copies. Its
first two shards each used arrays of 75,010 raw and 132,055 logical
u32 words and took roughly 14 to 15 minutes each. That time is for
the three-arm process and excludes the initial Rust harvest.

## Clean check at dc92ac9b

[observed] All 17,332 vectors matched under native optimization, forced
ASan/UBSan checks and Pilot, then again through the native ABI and Wasm
in Node. The 52 shards ran 2,439 replay batches plus 156 repetitions
of vendored tests. Together they compared 1,641,450 raw rows, 1,174,578
successful tokens and 4,756 diagnostics. The focused run passed 54/54
and caught all 25 seeded changes. Lean approved 637 of 1,101 sites
and kept 464 checks on both targets. The 36,065-byte Wasm build exports
the scanner, lexer and unit lookup. The integration run passed 167/167
contract-syntax and 1/1 contract-validate tests with the three lexical
files replaced. See [the recorded counts](evidence.json) for the
per-file test reach and non-lexical cases. None of these comparisons
establishes parity for the independent source groups outside lex.

## Joining the file groups

[observed] After merging 4c2a6677 I copied text and number from base
snapshot 002 unchanged. The older base tests remain in the focused
suite. The native consumer generated by oracle/imports.py passed
100/100 constructor tests on dc92ac9b. Of 123 declarations, 20 use
boolean fields and three use nested records. The compiler refused
those 23, a public sum, record parameters and record results crossing
modules. Both explicit build targets require a standalone file.
The join still has to cover the whole group graph. I kept all names
and layouts intact. Minimal cases and output are in the lane report
under Friction. The ordered join reads each group's sources.txt and
checks the 93-file partition and duplicate declarations before builds.

## Cursor and concrete syntax

[observed] Applied the scratch capture to a private entry that returns
the Rust grammar events without building a CST. A separate binary
linked to unmodified Rust calls the public parse and lex APIs for
answers. The 114 inputs include malformed and nested forms, the
formatter fixture and 96 seeded strings. K produced 375 preorder nodes.
All 13 three-arm checks passed, 13 mutations were rejected, the Wasm
projection matched, and 167 syntax and one validation tests passed
through the K lexer and CST builder. Lean certified 780 of 1,535 sites,
leaving 755 checks. See [cursor evidence](cursor/evidence.json).

[observed] The first verification of the new builder reported
'cs_build_cst (function 151)' and 'Lean cutpoint check failed'.
Bound the depth to an immutable local before the range and separated
the mutable slice arguments. The revised verify and both builds passed.
The sorted interval scratch, delimiter stack and preorder rows are
K-managed. Rust only unpacks returned children and paths in the builder
adapter. Rust still parses the grammar, supplies the slipped-source
result and dispatches expressions. Private cursor tests cover rollback
and exhausted storage. Those tests alone earn no differential claim
for the parser files.

[observed] The first spelling probe hit
'called Result::unwrap() on an Err value: LexError { id: "syntax-bad-number"'
on a[001]. Kept this source, used the parser's recovering tokenization
and added the valid a[1] case. The K replay initially hit
'LSR0002 expected binding name; found fail'. Changed the local name.
The first line-budget mutation failed test_cs_cursor_line_cache only
(7/8 passed). The intended digit replay had been loaning spare lines.
It now also checks the exact required capacity, after trying one
word less, preserving the private test and mutation.

[observed] The geometry comparison originally retained a shared raw
view while asking the next pass to write the same loan. Verification
reported 'LSR1003 aliasing conflict on raw: cannot acquire Exclusive
access while Shared lock ... is active'. Using the view only for the
duration of the call freed the loan. The CST suite then passed 19/19
checks including 117 matched edit reports. The first 114 tree inputs
remain present. The extra three cover CR endings and duplicate lines.

[observed] Clean cursor check at 9c5c0e90 passed 19/19 three-arm cases
and rejected 28 targeted mutations. The 117 tree vectors include 378
nodes. The 95 repair vectors cover 36 calls, 38 numeric inputs and 21
words with three messages per word. The joined cursor module approved
823 of 1,611 sites with 788 residual. Wasm passed all trees, paths,
leaf streams and line counts. Integration passed 167 syntax tests and
one dependent test. The differential evidence for cst.rs covers
consumer behavior with grammar events and a slip result as inputs.
No replacement of the Rust expression grammar is implied.

[observed] The twenty-source join now scans for calls with the shared
cs_ prefix before verification. At 5652c1ea there were 414 declarations
and 97 distinct called cs_ names. In a scratch copy a deliberately
undefined call failed with 'cursor/parser.lsrk:161: unresolved call to
cs_absent'. A duplicate failed with 'cursor/parser.lsrk:162: CS_NONE
already declared at shared.lsrk:2'. The guard checks names only. It
does not validate the layout of a group's private buffers.

[observed] Differential development run at 5652c1ea passed 22 checks
and rejected 12 additional mutations. Inputs included 78 block
transactions, 65 pairs of error streams and 99 use declarations. One
stream contained 32 diagnostics, 30 of them retired, which must keep
all 32 rows. An ordinary 21-row stream was truncated to 20. The
parser's filter removes parsed errors on a refused lexical line.
Only the public original supplies the expected ID order. Diagnostic
input streams come from projections of the original parser before
the merge. The block capture uses unchanged private methods in the
scratch copy. Grouped imports await the vNext declarations producer.

[observed] During a manual resume of the development check, the
installer refused an unexpected scratch parent with
'AssertionError' at 'assert here.is_relative_to(Path(os.environ["TMPDIR"]).resolve())'.
A surrounding shell conditional suppressed errexit and let the next
step start. I stopped that Cargo process, retained the output, set
the correct scratch parent and reran from adapter installation.
Installation now exits explicitly on failure and evidence checks the
actual adapter sources present in the scratch workspace. The regular
check creates its working directory under TMPDIR as before.

[observed] Verified all 118 timer, naming, annotation and continuation
inputs against the corresponding unchanged methods in scratch. The
full cursor replay now passed 23/23 three-arm checks. The digit
spelling follows Rust Display via snapshot 002 base_display in
non-JSON mode. Test loans are the exact message length and one byte
shorter. A scratch subset script initially reported
'SyntaxError: unmatched ]' in its generated slice. I fixed the
subset runner and kept the committed loop over all mutations.

[observed] While the first combined sweep was replaying lex shards,
the coordinator pin moved from dc92ac9b to 378c10b8. Running cmp
against the starting pin reported 'differ: byte 1, line 1'. Discard
the mixed cycle for evidence. The opt-in shard cache uses the starting
pin and program bytes, so it cannot substitute a prior-pin pass for a
fresh result. The cursor check now also snapshots and compares pins.

[observed] At e1c90be60 the coordinator documented update 2, 378c10b8.
The pin file and the compiler's LSR0102 rejection of cs_absent confirm
the update. The lane environment K_PIN still named dc92ac9b. Use
the coordinator pin files in preference to that fallback. No entry
for this crate was present in SILENT-FINDINGS.md. The previous lexical
sweep was terminated with status 143 after the pin mismatch. A
scratch launcher then passed its cycle number through to check.sh
and got 'usage: ./check.sh [bench]' and exit 2. Clear the launcher's
positional arguments before running the full checks.

[observed] The 378c10b8 rerun of oracle/imports.py still accepted
100/123 records with 100/100 tests. Repeated all seven refusal probes
under Friction. Nested fields, bool, sums, cross-module record arguments
and results and the two explicit targets still require the join.
The nonliteral eq_at miscompile is fixed on this pin. The byte loop
remains useful because its contract returns false on a short window.

[observed] Sampled mutation audit at 378c10b8. The initial cst_build
sample accepted replacing events[j+2]>43 with false. The grammar table
accepted replacing the disjunction in the word window guard with a
conjunction. Cook accepted ignoring a lower matching opener, and the
parser accepted setting first_refused for a component even when a
prior component survived. Added tests for malformed ranges, exact and
short windows, crossing delimiters and first vs later refusals.
Reapplied those four changes in fresh copies. They failed
test_cs_cst_crossing_reject_invalid, test_cs_word_window_bounds,
test_cs_mismatched_closer_stack and test_cs_cursor_hidden respectively.
The changed word window also traps on an out-of-range subtraction.
The corresponding unchanged modules passed 56 lex and 24 cursor checks.

[observed] Added 145 messages and 10 duplicate-name checks from
unchanged parser methods in the scratch exposure. All 26 focused
cursor checks passed across three builds, including status, error ID,
message bytes, position and a short output loan. The parser now renders
units via the lexical table and base_display. The duplicate-attribute
search compares UTF-8 by range and reports the first repeated row.
The dotted-name audit found one equivalent mutation. Reading the
required EOF at the end of the token prefix fails the identifier
test before consuming anything. See mutation-survivors.tsv.

[observed] The fourth merge at ff3c572c6 built for native64 and
wasm32 without Rust. The focused lexer replay passed 57/57 on three
builds, including control characters immediately outside the whitespace
range and a refused string write retried into a larger loan at a
nonzero offset. The short loan may retain unpublished bytes.

[observed] With 21 sources the development verifier certified 1,051
of 1,957 sites, retaining 906 checks. The 38 cursor tests passed on
three builds. The 140 additional declaration cases compare recovering
and fail-fast modes on the same 70 inputs. Public parse_source_partial_raw
independently checks kept roots and diagnostics in recovering mode.
A scratch projection observes parser position, hidden names, timelines
and completed events on either exit. Cases include 19, 20 and 21
refusals, failures that consumed no input, nested slashdash prefixes
and a disabled duplicate of a live timeline. The production request
selects the next child without K recursion. The test driver supplies
only the timeline and ungrouped import productions. The complete
AST producer and deferred method resolution are still outstanding.

[observed] The focused lex check passed 61/61. The sampled mutation
audit now includes every file in lex/sources.txt. The generated
debug_ranges table has no candidate operators. Its Rust generator
and the committed bytes are compared by the full check. Two changes
to literals that the earlier sample accepted failed the new string
test. Of nine further survivors, eight failed dedicated tests for
empty attribute prefixes, nested template exhaustion, invalid type
roots or UTF-8 and query dispatch. One comparison at the vendor
prefix boundary is equivalent, as recorded in mutation-survivors.tsv.
Results are from seed 1 with at most five candidates per file. This
sample does not establish exhaustive mutation coverage.

[observed] Cursor integration from the fourth merge's snapshot
(20 sources before declaration requests) passed 26 focused checks.
All 55 seeded mutations failed their intended checks. Wasm matched
117 trees and 378 nodes. All 167 original syntax cases and a dependent
validation case passed over the runtime K lexer and CST builder.
The module hash and toolchain are in cursor/evidence.json. Subsequent
declaration and argument work has separate development results.
The first compilation of the scratch argument projection failed with
“error: missing documentation for a function” at arg_position and
after_else_capture. Documented both projections. The rerun captured
58 argument lists and nine else continuations.

[observed] The argument replay added 58 call lists and nine else
continuations. The 40 tests passed across all three builds. K compares
the unmodified parser's error locations, key spellings, numeric bits,
expression occurrences and extents, end position and depth. Child
expressions are restricted to numeric tokens in these vectors. The
test supplies one occurrence per number and stages row IDs in its own
store. Production tree allocation and arrow parsing await other groups.
The 21-source join certified 1,078 of 1,994 sites with 916 residual.

[observed] The 14 additional declaration and call mutations all failed
the intended tests on the 40-check development module. A subsequent
margin and retirement replay passed 43/43 tests with 1,095 of 2,044
sites approved and 949 residual. The 60 values came from public
parse_source_partial_raw with source ID 47, including 24 spanning
multiple lines. A scratch projection captured the grammar's input
ranges for the same strings. K selects bytes, normalizes CRLF between
lines, and preserves the first-line diagnostic span. The caller owns
the map keyed by the attribute span until the tree group lands.
Separate tests checked invalid scalar boundaries and refused writes
into both edit and diagnostic tables. Six retired-view cases compare
messages and edit text against the Rust parser method.

[observed] The seven additional margin and retirement mutations
failed the expected assertions. The combined snapshot from the fourth
merge still uses base 002. The later module takes fields, text, radix
and number unchanged from base 004. Compared all four with cmp. The
standalone join flattens number's field import as in base/oracle/run.py.
base_nibble handles hex and decimal digits, base_whitespace tests
decoded scalars, and base_encode_scalar writes escaped scalars.
Syntax retains escape length, braces, surrogate and error handling.
Both target builds of the 23-source module passed without Rust.
Lean certified 1,118 of 2,077 sites and retained 959 checks.

[observed] Base 004 passed the same 61 focused lexer and 43 cursor tests
across optimized native, forced sanitizers and Pilot.

[observed] With base 004 and call resolution, verification certified
1,148 of 2,125 sites and retained 977 checks. All 45 three-arm tests
passed. A test-only projection inserts a pending free call or method
before the original parser reads declarations, then records the real
file's errors, deferred entries and replacement order. Four spellings
crossed with all 32 combinations of declaration, hidden name, members
file host, in-block and method flags gave 128 cases. The free-call
message comes from the caller. The K pass selects the disposition,
writes method-shadowing messages and appends edit IDs. A capacity
test retries three calls after the last edit exhausts its loan. The
expression group still needs to produce these calls in integrated K.

[observed] Six targeted call-resolution changes failed their expected
assertions. The 24-source module built for native64 and Wasm without
a Rust tree. A seed-1 sample of five shared constants accepted a
change of CS_TOKEN_FULL from 4 to 5. The checks compared two uses of
the same constant. The lexer tests now check each numeric refusal code
at the external boundary. An additional case checks overflowing line
and column origins and an exact endpoint at u32::MAX. The unmodified
module passed 62/62 three-arm tests, and the same mutation failed
test_cs_no_publication on all three builds.

[observed] A second seed-1 sample accepted dropping the special
CS_P_GROUPED return from declaration resumption. The new test sends a
real grouped use through this edge and requires a suspended request
before the opening brace, with no hidden names. All five resolution
mutations in the sample failed. The new file-close tests first failed
with LSR1003, “aliasing conflict on rows”. A shared slice was still
live when the test changed the retired flag. Borrowing the slice at
each call fixed this. The 47 tests before the grouped-use extension
then passed on all three builds. Lean certified 1,173 of 2,155 sites
with 982 residual. The scratch adapter now forwards reserved words,
property diagnostics, stable file sorting and the lexer merge to K.
The Rust parser still produces the individual refusal records and the
migration group supplies the retirement predicate. Keep the affected
files at rung 1 pending a complete run.

[observed] The sixth merge joined 36 sources on native64 and Wasm,
certifying 1,568 of 2,734 sites. The tree manifest omitted controls.lsrk,
which its coverage row names and tests call. The join now appends such
group production files with a warning. Tree harvest first reused the
lexer's instrumented Cargo executable from a sibling workspace. Cargo
finished its test build in 0.29s with no compilation. The first 20 bytes
of inputs were five little-endian integers followed by a test name,
the exact lexer capture layout. Sorting the binary stream as lines
produced “stream did not contain valid UTF-8” in tree/oracle/vectors.rs
at 38:51. Isolate the Cargo target for each group in the root check.

[observed] The 24-source cursor integration in scratch passed 167 syntax
cases and the dependent validation test with the K property, binder
and error operations installed. All 48 three-arm checks passed after
adding grouped use and 66 file-close vectors. These vectors feed
pending errors into the original parser before EOF and compare accepted
IDs. The Wasm module matched the same 66 streams, 65 lexical merge
streams, 117 CSTs and 378 nodes.

[observed] With the missing control source included in the join,
both target builds passed with 1,651 of 2,834 sites approved and
1,183 residual. The 37 sources include the first tree, members and
walk implementations. Members passed nine parity checks. Walk passed
one check with 39 observations. The aggregate limits new source rows
to the verified build while the tree integration reruns.

[observed] Eight ordering and property mutations failed the intended
checks. The property-message seed then stopped with “AssertionError:
a property lives in the test”. The test itself has the expected text,
so two occurrences matched. Restrict this seed to the production
write's src argument. All 88 patterns are now unique in the captured
cursor test module. The original sixth snapshot still has the
ambiguous selector.

[observed] The isolated tree rerun finished successfully using the
repaired join and separate Cargo directory. The 749 state captures
collapsed to 41 distinct inputs. All 424 vectors in 21 tests passed
across the three builds, all eight mutations failed as expected, and
the adapter passed the 167 unmodified syntax tests and one validation
test. Wasm passed four state queries. The row for controls and the
three spelling, state and part rows now match the tree group's rung 3
coverage. The property-message seed with the qualified write and the
grouped-use seed both failed their intended cursor tests. These are
reruns, separate from the first combined check.

[observed] The fifth snapshot's cursor check completed on the 23-source
module (SHA-256 9332566a38aa7db05d89071c468a8c97d1dda3ff0b1529edae106121f3d7a923).
It passed 43 parity tests, 76 seeded mutations, 117 Wasm trees and
378 nodes, 167 syntax and one validation test. Both target builds
approved 1,118 of 2,077 sites. Its evidence predates the file-close
adapter. The 61-test lex check from the same snapshot passed. The
long lexical corpus replay continues.

[observed] The development join with attributes certified 1,226
of 2,222 sites. All 49 checks passed on the three builds. The 126
new captures call the original literal_line on two owner names and
63 inputs. K compares cursor position, accepted name and end token
IDs, value tags, diagnostic identity, span and message bytes. The
test child supplies single-token values and uses the tag as its row
ID. It does not cover general expression or physical unit parsing.
The new mutation runner selects the requested test family and its
transitive declarations after the full positive replay. It still
requires an explicit failure of the selected test. No compile error
qualifies. This keeps the full declaration and tree batches for their
own mutations without rerunning unrelated cases for every change.

[observed] The 25-source development module passed 96 seeded faults,
including the eight new literal-row changes. With edit geometry
exported the aggregate built from 38 sources on both targets, with
1,704/2,901 sites certified and 1,197 residual. The focused 25-source
module passed 49 parity checks and certified 1,226/2,222 on Wasm.
All 117 Wasm geometry reports matched the changed-line count, slip
result and balanced exact round-trip. The same run compared 117 trees,
378 nodes and 131 diagnostic streams. All 168 integration tests passed
in scratch with K providing lex_cst and measure_edit_geometry over
preorder rows. The Rust grammar still supplies events and slip success.
The exported result record has two boolean fields. This works at
the generated ABI even though K module imports require integer fields.

[observed] Adding a short row and short message retry raised the
cursor suite to 50 three-arm tests. Four further mutations failed the
new test, checking exact row capacity, the published value ID, line
adjacency and message exhaustion. This run used the geometry export.
The previous 96 mutation results were recorded before adding that
export. A clean combined run will exercise all 100 on one snapshot.

[observed] The separate kmutate sample rejected five of five faults
in cursor/attributes.lsrk. A local 12-vector check ran the replay
with one worker and reverse order, then hit the optional cache on
the second invocation. Writers now lock each generated program's
cache entry until they have a passing log. This small check tests
cache use only and is not included in corpus evidence.

[observed] The initial signature run rejected out-of-order arguments
with LSR0109, “named argument id does not match parameter word”.
Passing word before id fixed the diagnostic renderer. The 26-source
cursor join then verified with 1,274 of 2,291 sites approved, 1,017
residual. All 51 tests passed on the three builds. The reference
projection called the unmodified fn_decl and action methods on 54
inputs. It compared final cursor position, parameter tokens, type
presence, duplicate locations and the exact diagnostic ID, text and
span. The replay supplies one-token types, numeric bodies and empty
action blocks. Production callers still own type parsing, refinements,
expressions and the statement list.

[observed] All nine signature changes failed the requested family.
The 39-source aggregate built without a Rust tree for native64 and
Wasm, certifying 1,752 of 2,970 sites with 1,218 residual. This join
includes controls.lsrk via the group coverage rule. The long lexical
checks are still running from the earlier merge snapshots, separately
from the 39-source builds.

## Single-writer ledgers

The seventh merge brought a second source of coverage for members.
R6 assigns every row to its writer. The root now holds just ten rows
and a clean full check creates a scratch inventory against the Rust
pin. At 57ddbe47c the manifest and assigned ledgers reconciled to
93 paths and 41,181 lines. One foreign untouched declaration placeholder
was excluded and reported to its writer. The resulting program matched
the combined build byte for byte. Lexical reachability of test inputs
remains independently checked for all twelve test files, including
four AST-only cases in inline/tests.rs. No test claim is inferred
for a group whose ledger has yet to land.

## Dispatching a view node

The Rust lexer admits ASCII identifier heads. K uses those bytes for
the component test and checks a platform key before interpreting a
dotted map operation. Four token rows cover both forms. The original
parser produced 88 cases including 24 seeded names, retired keywords
and depths 255, 256 and 257. The replay compares node variants,
continuation results, the children cursor, refusal IDs, all four span
fields and message bytes. It does not compare the child expression
tree. Those productions still run in Rust in the scratch adapter.

The initial replay passed 52 tests on three builds and Wasm matched
all 88 requests with the same token prefix. The added loan test passed
separately on the three builds. It checks refusal at one byte short,
exact retry, malformed rows, a truncated prefix and a missing newline
message loan. The 27-source cursor join certified 1,336/2,365 sites,
leaving 1,029 checks. Native integration and mutation results follow
separately. The adapter allocates a new token vector, a text buffer
and a message buffer per call. This run measures correctness only.

## Seventh merge group replay

Tree checked 1,876 vectors and 723 assertions, passed 46 three-arm
checks plus 46 Wasm checks and rejected 37 mutations. All 168 tests
passed through the tree adapter. Walk passed 39 observations in one
parity test. Members built with 955/1,513 sites approved on both
targets, then failed at layouts.rs:41:49 with
``error[E0277]: the trait bound `contract_syntax::params::ParamValue: Default` is not satisfied``.
The adapter fixture asks for the default before visiting ParamValue.
LEAD-NOTES.md records the sample needed. No integrated members replay
is claimed from this run. Previously any group failure prevented
the final independent lexer run. The root check now records group
statuses, runs lex even after failures, and refuses aggregate evidence
unless every group succeeded.

The separate node integration at e1a2f10a1 passed all 167 syntax
tests and the contract-validate test with node_inner removed from
the scratch parser. The 16 new node mutations and one existing CST
mutation were refused in targeted runs. Wasm also repeated the 117
tree and geometry checks and the 65 merge and 66 close streams.
The Rust compiler reported the former stray diagnostic helper
as unused after routing both keyword errors to K.

## Statement requests

K distinguishes contextual resource verbs, let and send from assignments,
calls and bare names. It checks the nesting limit before consuming a
token, closes each child once and retains the parent depth after errors.
The Rust comparison used 115 complete statements, including 24 seeded
names and cases at depths 62 through 65. The 54-test cursor suite
passed on all three builds. A separate frame test passed on all three
with a refused nested call, a failed child, a missing frame and a
short diagnostic loan. Lean approved 1,380 of 2,413 sites in the
28-source cursor join. The comparison uses numeric children and simple
source targets. For if and match it checks the entry cursor and
dispatch only. Collection detection comes from the declaration group.
The full scratch parser has yet to adopt statement requests.

## Statement adapter

The eighth snapshot used the unchanged upstream 57ddbe47c and the
lead's statement requests. Both targets built 46 files and Lean
approved 2,058 of 3,408 checks. The 13 seeded statement mutations
failed in their intended tests. The later adapter lends up to five
rows and three times the token text plus 512 bytes. A four-word
state loan distinguishes a failed head with a named target from
a failed head without one. Failed send assignments can publish
a binding before failing on the equals sign. K also owns the close
and returns the parent depth before forwarding a failed child.

Three builds agreed on all 56 focused cursor tests. Wasm matched
115 heads, 53 closes and one cancellation with 1,405 of 2,442
sites certified. The native adapter build with its additional ABI
view approved 1,406 of 2,443. The differential still uses a simple
child grammar. Additional Rust side tables and nested statements
are observable only through integration. No timing improvement
is inferred. The crossing and separate scratch vectors add work.

The statement adapter passed all 167 syntax tests and the dependent
validation regression. Ten mutations of the bounded interface failed
in the intended tests. The compiler moved to 2f0700f0 during this
cycle. Only a fresh run with a stable pin can publish new evidence.

## Conditional chains

Rust treats an elif as a nested if for depth and tree layout. It
recognizes disabled alternatives and the special else-when error
only after the initial if. A live else uses ordinary indented
statements. Disabled ones use the block helper that accepts disabled
items. Substituting either helper for the other changes diagnostics.

The K comparison passed 57 tests on three builds. Its 87 conditional
cases check token progress, disabled event counts, keyword spans,
then and else lengths, refusal IDs, messages and four span fields.
The driver also checks depth after every success and failure, through
the depth limit. The separate short-buffer and discard restoration
test passed on all three builds. The conditions and assignments use
a restricted child grammar. Rust still builds the full conditional
tree in the native adapter. This is partial coverage of blocks.rs.

## Imports on compiler 2f0700f0

All 15 mutations of branch storage, depth, restoration, guards,
diagnostics and folding failed in their intended tests. There are
163 cursor mutation seeds. The earlier full runs began on a different
pin. These counts describe the additional focused checks.

Update 3 supports both explicit targets in a graph. A three-file
program passed a shared span to a function in a second module and
returned it from another function there. The parity test passed
and both builds approved 1/1 site. All 100 eligible shared records
passed their construction tests again. The first full import line
failed with LSR0202 for 91 unused records. Selecting the nine
referenced types built 47 files on both targets, with Lean approving
2,123 of 3,487 sites. All twenty boolean records and three nested
records failed the import probe. A minimal sum failed LSR0203.
The root generator keeps those declarations local. Only the scratch
copy gains public visibility. The schema and its order stay fixed.

## Action match arms

The 59-test replay matched 91 action match inputs. It uses a single
subject token, the original enum predicate, one-token patterns and
numeric assignments. The comparison covers disabled alternative
events, option binders, which arm lists survive, body lengths, source
order, token position, depth and exact refusals. The frame and
payload checks passed separately. The Rust closure captures option
slots outside the discarded parser tables, so an otherwise disabled
option arm still fills its slot. A disabled enum arm is omitted from
the published list. The comparison confirmed this distinction in both
orders. The native parser still constructs the original match body.

## Combined statement construction

All sixteen seeded match changes and the reselected send opener failed
in their intended tests. There are 179 cursor mutation selectors.
The ninth aggregate on 9a723f226 included the expression owner, the
declaration owner and the view owner. Its 77 sources resolved 343
distinct calls and imported 11 records. Both builds approved 3,930
of 6,373 sites, leaving 2,443 runtime checks.

Three additional tests on the 79-source graph passed on all three
builds. They exercise private allocation prefixes and row relationships
unobservable through the Rust AST. Two consume lexer output and the
expression owner's lookahead, and call its actual pattern parser for
qualified, string and wildcard patterns. The option case checks the
tuple and name range. The nested conditional test supplies one checked
body to both arms. One cell short of the final allocation the fold
returns CS_NONE without advancing any live length. The exact-size
retry preserves the inner and outer source lines. The three checks
run with the full graph. Mutations use the corresponding standalone
declarations needed by each test. The scope excludes general child
expression evaluation and the top-level file commit.

Six assembly mutations failed in the intended tests. They changed
nested spans, inner and outer publication, pattern row type, tuple
type and rollback after the last row failed.

## Group report provenance

The tree and members checks write their evidence in the temporary
target directory named on the first log line. Other checks write it
next to their group code. A committed copy can be older than a fresh
successful run. Run group writers in a clean scratch copy without
past reports. Bind each result to the successful status and to both
pins. The ninth tree run reported 1,876 vectors, 723 assertions,
61 three-build tests, 61 Wasm tests, 168 integrations and five
supplemental tests. The loader selected that report and refused an
absent cursor status.

## Match binder ownership

The new capture reads the owner-keyed name map after the original
statement returns. Of 91 action match inputs, 24 retained a binding,
including 15 that returned an error. Removing just that additional
word from each result reproduced the older byte stream exactly.
The replay matched all of them and passed 61 checks on three builds.
A short side loan preserves the input position for retry. A missing
closing parenthesis occurs after named_ident, so the name remains
visible even on failure. A disabled arm keeps its local option slot,
while its entry in the parser name map goes away.

The corrected 79-source build on 2f0700f0 approved 4,002 of 6,456
sites on both targets and in both module arrangements. The imported
Wasm build passed four queries and matched 1,641,450 raw tokens in
17,332 saved inputs. Including assembly.lsrk in coverage originally
made the per-group fallback select it twice. The fallback now leaves
it to the final join. Lex with cursor, declaration and expression
selections all generated their own independent inputs without it.
The final combined graph remained byte-identical.

## Tenth merge

The tenth fetch was unchanged at 9a723f226. The 80-source graph
approved 4,008 of 6,471 sites with 2,463 residual. The three
assembly checks and six mutations passed again. The corrected members
fixture enabled 2,017 vectors, 567 parity checks, 567 Wasm checks,
38 targeted faults in 65 negative tests, 84 sampled faults with
zero survivors, 168 original integrations and three panic checks on
2f0700f0. The group owns nine complete files. Its own ledger is the
only source for those claims. The 91 binder cases had nine more
negative checks, all caught, taking the cursor total to 188 before
the interval tests.

## Grammar marks in the native parser

The scratch parser used to look ahead and back in Rust for raw
indices. Each instrumented file now lends one column of raw IDs to
K. The normal K path uses the same search over token rows. Both
paths write a checked four-word interval. The parser chooses the
grammar boundaries and keeps its Rust vector as the event receiver.
The syntax and validation suites passed all 167+1 tests with the
original record method removed.

Sixteen sources gave 979 pairs of prefix lengths including reversals
and synthetic tokens. Only 345 pairs produce an event. Native,
sanitized and Pilot builds passed all 62 tests. Wasm agreed on the
979 probes, 117 trees, 378 nodes, 117 geometry queries and prior
diagnostic and dispatch vectors. Both builds approved 1,499 of
2,557 sites, leaving 1,058 checked at runtime.

An initial mutation of the capacity test survived because the caller
and writer independently refused the short loan. The writer now
checks the only slot in the native loan or the next slot of the
K log before touching any word. The original short-buffer mutation,
the mark mutation and ten new interval mutations all failed their
intended tests. The 198 cursor seeds include earlier families.

## Conditional adapter

K now selects the continuation after each then-body in the native
parser. The adapter holds a lazily encoded row loan per parser, drives
Rust expressions and body closures, and reassembles Rust values. A
failed output loan keeps the previous cursor and depth. Both targets
approved 1,510/2,572 sites with 1,062 residual. Wasm passed 12
continuation checks. Native, sanitized and Pilot passed 63/63 tests
including the 87 branch vectors. A mutation rejecting depth 64
initially survived because a nested assignment can fail first.
The new boundary test calls the suffix function at 64 and 65.

At depth 64 the direct test caught the mutated check. All six
conditional suffix faults were rejected. The adapter passed 167
syntax tests and one validation regression with the recursive
stmt_if_kw removed. The compiler reported two unused lookahead
methods after the replacement. Those methods were only needed
by the original Rust conditional parser.

## Statement assembly with the eleventh merge

The combined statement path uses collection write detection from
decl, cs_p_expr from expr, cs_p_record_extent from view and the tree
owner's row checks. The three original joint tests now parse the
match subject. Three more tests cover actual let and assignment
expressions, short extent storage and retry, missing expressions,
trailing tokens and collection write dispatch. All six passed under
native, sanitized and Pilot execution.

Both forms of the 105-source join approved 6,373 of 10,191 sites,
with 3,818 residual checks on native and Wasm at 2f0700f0. The
imported version used eleven shared records. Three joint tests
and six mutations passed on that snapshot. The subsequent
six-test statement suite rejected all 13 mutations. The eleventh
ledger reports 29 complete files with 9,647 lines. Of these, six
files were newly reported complete by walk and expr. Their landed
reports and the independent reruns have distinct scopes in
lead-evidence.json.

## Calls and native statement comparison

The ten-test joined suite now includes callback and dotted arguments,
all three resource verbs, source aliases, lowered and plain names,
invalid argument separators and missing source components. All ten
new mutations plus the earlier narrowed selector were rejected.
This gives 23 unique seeded faults across the two sweeps.

The native and Wasm builds of the 105-source graph exposing
cs_p_action_line approved 6,465 of 10,295 sites, with 3,830 residual.
The Wasm harness read 115 Rust results from the frozen replay archive.
It matched the name, variant, span, final cursor and restored depth of
44 statements, the text, code, span and cursor of 69 refusals, and
two child requests. Each refusal was repeated with one byte too few
and left the state untouched. Native replay through the generated
bindings reproduced all 115 traces, including the initialized row,
cell, range, kind, edge, byte and side table prefixes. The two
control cases only check the head and reserved depth in this test.

## Joining statement match arms

The combined parser now calls the expression pattern reader, uses
the view case terminator and records option binders in the same
header call. Twelve original match_capture refusals supply expected
text, spans, consumed token counts and retained names. Each short
message attempt used one byte less than the diagnostic, checked the
unchanged published prefixes and retried. The 11-test suite passed
under native, sanitized and Pilot execution.

## Line and option operations in the native grammar

The scratch parser now asks K for block continuation, blank-line
skips, newline and item-end checks and synthetic option binder names.
The adapter reuses the loan for conditional suffixes. Removal of
the old lookahead methods also removed the unused-method warnings.
All 65 parity tests and 167+1 integrations passed. Both builds
approved 1,523 of 2,587 sites with 1,064 residual. Wasm matched 14
line operations and nine binder IDs. A nine-seed sweep caught the
eight new faults and the repeated line index budget fault.

## Twelfth merge at aa1a78cb3

The combined rerun used the same compiler and 105 sources. The
imported and standalone builds both approved 6,465 of 10,295
sites. The graph reproduced the focused trace hash across all
115 statement probes. Ten tests passed and the whole set of 23
statement mutations was rejected in a single run. The later case
header changes passed six new mutations and the three original
match mutations. Tree and members passed the eleventh checks.
The ninth cursor report covers 58 tests, 163 rejected mutations
and 168 integrated checks on the smaller grammar.

## Native token expectations

The scratch grammar delegates punctuation, keywords, case words,
identifiers and field names to K. At scratch/expect the 66 tests
passed on all three arms. Wasm matched 100 Rust expectations
including 93 diagnostic retries. The eight new seeded faults were
rejected. Both targets approved 1,532 of 2,600 sites with 1,068
residual. All 167 syntax tests and the dependent validation test
passed with the adapter installed.

## Whole name module replacement

The installed test adapter replaces the complete parser/names.rs.
No table or message is copied from that file. K issues the name and
span results, commits successful lookahead, and sets the expression
depth after a dotted argument's child returns. A caller still parses
that child. The adapter translates three temporary references back
to a Rust enum for clients. The non-consuming platform predicate
also supplies the vnext key lookup.

At scratch/names-abi all 67 tests passed across the three builds.
The vector fragments matched the committed compressed files. Wasm
matched 118 name projections, 63 short-buffer attempts, 100 token
expectations and 93 short token loans. Both builds approved 1,553
of 2,630 sites with 1,077 residual. All 37 targeted changes were
rejected, including ten new policy faults. The installed crate passed
167 syntax tests and one dependent test.

Two harness attempts failed first. The adapter hit “missing
documentation for a function” at is_reserved. It now documents
the public function. The replay tried to assign a different slice
to a local and got “[LSR1013] cannot rebind slice/view”. Pass
immutable words to the replay helper. Both diagnostics are retained
in scratch/names-abi under missing-docs.log and slice.log.

## Name audit follow-up

With seed 1 and max 5, kmutate sampled five of 456 possible faults in
cursor/names.lsrk. Three were refused. Two survived. The first changed
the empty-write boundary in cs_p_print_atom from > to >=. Added a
zero-width token at the exact end and one byte past it. The second
accepted any punctuation after a timer key in place of equals. Added
two Rust projections of a timer with minus, plus and dot separators.
Both exact mutations were rejected on replay. The 68-test run included
the new source repair exports. Wasm matched 120 name cases and 65 short
loans. The full cursor sweep now includes both regression seeds.

## Thirteenth joined check

Both forms on 28f8fff1d built for native64 and wasm32. Each
approved 6,498 of 10,337 sites with 3,839 residual. The native
and Wasm statement traces agreed on all 115 probes. All 11 joined
tests passed and all 29 assembly faults were rejected. The complete
eleventh cursor rerun on aea779b74 passed 63 parity tests, 204
mutations and 168 integrations. The twelfth tree, members and
walk checks passed. These results precede the module replacement.
The lead evidence separates the later focused runs.

## Source repair integration

The scratch migration parser now uses a K line index for both numeric
spellings and margin extraction. The scratch parser keeps the backing
loans, copies the outputs and applies K edit plans. The per-file driver,
optional type rewrite and attribute reparse remain in Rust. Keep this
row partial. Lean approved 1,575 of 2,653 sites with 1,078 residual
on each target. The strengthened replay passed 68 tests, 24 targeted
mutations including ten new faults and 168 integrations. Wasm matched
74 numbers in 38 inputs, 60 margins, six retired view repairs and 36
method edit vectors.

The initial source used one edit marker for two parameters. K rejected
the second as read-only with LSR1003. Mark both separately. The first
Wasm reader missed three span fields and the replacement at the end of
each retired record. Its next case got zero instead of status six.
The additional K comparison initially failed test_cs_retired on all
three arms. Preserving the message offset alone did not fix the
failure. Separate output rows for the second call preserved the
earlier fixture's sentinel checks on subsequent cases. See
scratch/repair-abi/{readonly,build,offset,reused-state,strong}.log.

## Querying editable CST nodes

A user may change the public children or their token text. The
original compact range queries assume unmodified parser output.
The new stream path computes text, counts, balance and offset
lookup for the public form. The scratch adapter translates each
borrow to a preorder stream and maps the answer back to the
original node reference. It still pays to encode the entire tree
for each instance call. No performance claim follows from these
checks. The grammar outside cst.rs still supplies parser events
and the parse outcome for slipped input.

The initial 228 Rust projections missed a high-word shift change
on the start offset. The query_high mutant passed 1/1 checks.
Added the byte before the large offset to all 38 trees. All 266
Rust projections now match on the three builds and Wasm. All 70
parity tests passed, including malformed streams and capacity
refusals. The rerun rejected 21 targeted changes including the
shift. Lean approved 1,613 of 2,702 sites on both targets with
1,089 residual. Native integration passed 167 syntax tests and
one dependent test. Logs are in scratch/cst-query.

## Integrating public span and type operations

Both cursor and lex drivers install K span projections, ordering,
token conversion, decimal Display, TypeExpr Display and typed events.
The adapter encodes type rows exactly as the Rust vector generator
does. Constant constructors, the Rust Debug formatter and the
caller's hashing algorithm remain in Rust. Keep lib.rs partial.

The first adapter passed 168 integration tests while producing the
wrong hexadecimal Debug output. A direct comparison failed with
“stock/projections.txt installed/projections.txt differ: byte 3283,
line 104”. The caller's x? and X? flags must reach each field. Use
K coordinate words as input to Rust debug_struct. In scratch/lib-final
all 168 integrations passed. All 64 coordinate pairs, 48 typed event
selections and 110 type displays now match the unmodified crate.
The earlier mismatch is in scratch/lib-only/hex-failed.log.

## Fourteenth merge and public reports

The new decl and view ledgers each supply nine complete files with
current-pin group reports. The tree ledger moved ast.rs, controls.rs,
spelling.rs and ast/vnext.rs to differential evidence. Those rows
remain complete at rung 2. On the lead inventory convention the
combined 93 paths include 45 complete at rung 3, four complete at
rung 2, four partial and 40 untouched. Each group's own tests run
in isolation. A complete row does not establish an integrated file
parser or whole-crate equivalence.

The 105-source graph and standalone files from 61f82607a approved
6,624 of 10,509 sites, 3,885 residual. The imported graph matched
115 native and Wasm traces. Eleven joint tests passed and 29
assembly mutations were rejected. Collector change 042cc9b33
was applied to that run's scratch driver to read the new group
reports. A path test accepted the three new report locations
and rejected all three source-tree paths. The preceding view
run passed 15 and 3,891 parity checks, 224 Wasm extents and
3,886 Wasm requests, plus 168 integrated tests.

## Indented block callbacks

K chooses ordinary and disabled children, emits completed intervals
and publishes only the retained handle list. The Rust host still
invokes the grammar closure and isolates Rust side tables. The ABI
now receives raw token indices in the same rows as the cursor.
Captured the original block refusal messages with the 78 cursor
traces. The 71-test replay passed on all three builds. Wasm matched
all 78 cases with 11 short diagnostic loans and 56 discarded items.
All 16 focused mutations were rejected. Both targets approved
1,635 of 2,730 sites, with 1,095 residual. The native run passed 168
integrations before combining with the latest public operations.

With the public adapter included, the same native block code passed
all 168 integrations and the 64 coordinate, 48 typed event and 110
type display comparisons. The installer supplies the trailing blank
line of the replacement. Both scratch installations contain the
same block implementation.

## Match callbacks

The native adapter now calls K for the arm request, optional binder,
header, duplicate checks, option slots, body handles, missing arms
and statement tag. Child expressions, patterns, terminators and
Rust map storage remain with the host. A scratch probe reuses the
Rust capture function and identical inputs against the installed
parser. The first generated probe omitted the documentation required
by the crate. Restoring it let the comparison run. All 91 binary
projections matched, including names and positions on errors and
discarded arms. The 71-test replay passed, seven new mutations
were rejected and all 168 integrations passed. Both builds approved
1,648 of 2,746 sites. The parser/blocks.rs row remains partial.

## Conditional chains

K folds a list of typed child handles inside out. The native
adapter reads the published order and follows the selected list
handles. Both targets approved 1,655/2,761 sites. The 72-test
three-way replay and all 168 integration tests passed. The native
probe matched all 87 conditional traces and 91 match traces.
Wasm checked the 40 successful chains against the Rust captures
and retried a short output for each. One initial mutation used
CS_ST_MATCH outside the reduced test's dependencies, producing an
unknown identifier. Using its numeric tag made this a behavioral
test. All eight chain mutations failed their intended family.

The fifteenth combined run first stopped at the lib.rs ledger
assertion after its two builds and statement comparisons. The
root now checks each rung-three source against its declared owner,
including all four lex paths. Tests removing lex, decl or cursor
from the joined group list each failed as expected. The run
resumed at the ledger with the corrected driver.

## Discard rollback

The host now lends two typed table slots per invocation. K chooses
the active slots on entry and exit, along with the next binder
counter. A separate depth return uses the K conditional frame.
Native and Wasm approved 1,672 of 2,788 sites. All 168 integration
tests and both installed statement probes passed. Wasm matched 64
discard frames, invalid loan checks and depth returns. The first
Wasm run had the previous export list, and a private test used the
reserved binding out. The corrected replay passed 73 tests on all
three builds. Three mutation anchors occurred twice and now include
the following field. All 22 focused mutations were rejected. Keep
blocks partial at rung 3 while Rust schedules typed children and
keeps the typed side tables.

## Token access in the installed parser

The same K position functions drive the private cursor and the
native parser's peek, next and lookahead calls. They distinguish
the token selected at EOF from a position already beyond EOF.
Punctuation and identifier predicates share the immutable token
loan. The three-way cursor suite passed 74 tests and rejected ten
focused mutations. Wasm matched 485 positions and 40 comparison
probes in addition to the prior checks. Both targets approved
1,686/2,800 sites, leaving 1,114 residual. The native run passed
168 integration tests and 91 match and 87 branch projections.

## Pinned CLI baseline

In the fourteenth run the tree adapter passed 168 syntax and
validation tests and 285 tests across analyze, types and lower.
The additional CLI pages suite passed 11 tests and failed
plain_plans_keep_their_wire_image at pages.rs:317. Running the
original CLI with the untouched pin reproduced the same failure.
A program linking each CLI library separately called compile_path
on the same apps/hello/app.contract and compared plan.encode()
directly. The complete 257-byte results matched. After zeroing the
eight schema bytes, both SHA-256 values begin 5e1cbc29. The test
expects 394a5da3. See LEAD-NOTES.md for the full values.

## Recovery boundaries

The optional spelling scan calls the grammar only for potentially
relevant source. The grammar still identifies actual type positions.
K selects the number of margins for a candidate file, whether to
merge lexical refusals, and the token indices bounding an attribute
expression. Rust still runs parser children and applies source edits.

The 75-test cursor run passed. All nine additional mutations failed
their targeted test. Native and Wasm approved 1,692 of 2,806 sites
with 1,114 residual. Wasm matched 27 recovery outcomes and 440
attribute boundaries. Installed and original private calls matched
10 optional rewrites and 108 attribute values or refusals. The
91 match and 87 branch captures still agreed. All 168 integration
tests and the 64/48/110 span, event and type comparisons passed.

## Call argument iteration

A dotted key has two different extents. Its spelling uses the entire
path, but its source span is that of the first token. The first
adapter passed the 168 Rust tests and failed the private parser
capture at byte 351. Returning the first token index from K fixed
the discrepancy. The installed parser now uses K for iteration,
key extraction, punctuation, depth, handle order and diagnostics.
Rust still runs child expressions, constructs typed nodes and records
their intervals. The two obsolete private dotted helpers are removed
from the scratch adapter.

All 58 lists matched, including nine new mutation checks on the step
protocol. Wasm replay covered 171 arguments and 144 short loans.
The 75 cursor tests and 168 installed Rust tests passed. Native and
Wasm certified 1,713 of 2,829 sites, leaving 1,116 residual.

## Numeric attributes on compiler 9d7587d8

K folds a numeric negation only after the expression parser returns
the entire attribute value. The sign bit changes even for zero.
The number's end column extends the minus span only on the same line.
Unquoted length diagnostics use K decimal rendering, preserving the
full spelling of large finite numbers. The Rust adapter supplies
expression tags and records the resulting occurrence.

The 76 parity tests passed. All eight added mutations and three
existing unit mutations were rejected. Native and Wasm approved
1,718 of 2,835 sites with 1,117 residual. Wasm matched 48 numeric
folds, 20 unit probes and five short loans. All 168 integration
tests passed. The original and installed parsers agreed on 70
attribute expressions including adjacent and separated suffixes,
malformed input, negative zero and a multiline group.

## Compiler change during the seventeenth merge

The standalone input at 03bed92cd and d3b9ae7f4 has SHA-256
41f49382d3c401b14e9518f7a04df025b8b539e4c560dee680cab0cadc3ee2dd.
The compiler change from 2f0700f0 to 9d7587d8 left 3,902 residual
checks out of 10,636 sites, down from 3,912. Counts by function
show two more in base_exact, seven fewer in cs_decl_route, three
fewer in cs_one_spelling_edit and one fewer each in cs_cst_address
and cs_p_keyframes_decl. The runtime guards stay enabled.

The same 100 public records passed all 100 import tests. The
imported production graph uses eleven. The lexical run at aea779b74
finished 52 shards, 25 mutations and native and Wasm replay. The
last pin comparison detected the change and refused publication.
See lead-evidence.json for the group statuses on that snapshot.

## Literal line adapter

The native parser now drives style and keyframe lines through
cs_p_literal_step. The token loan carries decoded strings so a CSS
rewrite can quote newlines, quotes and Unicode exactly. K selects
the name token, terminator, timeline exception, refusal and published
rows. Rust runs the expression and physical-unit parsers, records
extents and translates handles to typed attributes.

Original and installed parsers matched all 126 lines byte for byte.
Wasm matched 76 accepted rows and 114 short loans on those same
lines. Native and Wasm approved 1,736 of 2,855 sites, leaving 1,119.
All 76 parity tests, eight new mutations and 168 integrations passed.

## Element lines

The parser now asks K for each positional expression, attribute
value, bare flag or terminator. K picks the platform key extent,
classifies continued lines, canonicalizes computed style keys,
detects duplicates and chooses margin ranges. Rust retains child
parsing and the typed result vectors. A mutable slice binding failed
LSR1013. A helper now takes either the original or canonical name
as a borrowed argument for one call.

All 64 private element lines matched the original parser, including
the results, spans, margin ranges, cursor and last depth. The 77
parity tests, 12 new mutations, corrected sentinel mutation and
168 integration tests passed. Wasm covered 36 requests, 28 name
decisions and 42 short buffers. Native and Wasm approved 1,763
of 2,896 sites with 1,133 residual.

## Import rows

cs_p_import_line returns the first completed name even when parsing
the alias, path or terminator later fails. Rust uses the index to
update the source map. The grouped child still handles slashdash
and grouped names. K resumes after its closing brace and checks the
same tail as for an ungrouped import.

All 99 original import vectors matched natively and in Wasm.
The latter covered 63 names and 99 short loans. All 78 parity
tests, 168 integrations, seven new mutations and the corrected
statement mutation passed. Both targets approved 1,777 of 2,912
sites, leaving 1,135 guarded at runtime.

## Base 006 and eighteenth merge

The published verifier identified three outdated helpers. Snapshot
006 changes number, radix and text. Fields was already identical.
The check now verifies the complete vendored set before joining.
A disposable group tree preserves the path from contract/syntax to
the published base snapshots. This lets the expression audit validate
its private copy without modifying the checkout.

The eighteenth merge reclassified three expression files as partial.
All 105 sources with snapshot 006 built together using both layouts
on native64 and wasm32. The builds certified 6,821 of 10,762 sites,
leaving 3,941 residual. Both targets agreed on 115 traces. Eleven
assembly tests passed and 29 mutations were rejected. These results
exclude group reruns still in progress.

The preceding tree comparison reached three identical failures in
the original and installed CLI tests. The plan digest and contextual
entry list differed from their expected values. The third test,
a_template_location_names_its_path, expected a refusal and received
a plan on both sides. The matched failures remain excluded from
the adapter's passing integration counts.

## Declaration recovery on base 006

K decides when to stop after child errors, which names a rejected
declaration hides and where to resume. The Rust adapter appends
the already captured errors and moves the selected names into typed
storage. Its independent capture compares the cursor, kept file flag,
diagnostics, hidden names, event rows and accepted declarations.

All 140 captures matched. The 79 parity tests, eight new mutations
and 168 integration tests passed. Wasm covered 320 combinations
and 24 short loans. Both targets approved 1,805 of 2,954 sites
with 1,149 residual.

## File close and deferred calls

The installed parser now loans all declared functions, shapes and
component actions, plus hidden names and pending calls, to K.
K selects free-call edits, rejects shadowing methods and marks
cross-file action decisions for deferral. Rust retains typed errors
and writes the chosen edits in K order. A mixed six-call test checks
that skipped names do not shift the selected IDs.

All 128 original call-resolution probes matched the installed
parser and Wasm. Wasm also matched 56 diagnostic strings and 60
short loans. All 80 parity tests, eight new mutations and 168
integrations passed. Both targets approved 1,828 of 2,982 sites,
leaving 1,154 residual.

## Declaration heads and timelines

In the installed parser K selects each top-level child and writes
the declaration diagnostics. The callback sees slashdash separately
so it can allocate a fresh file for a discarded declaration. Timeline
rows use an ordered loan of earlier keyword indices. A duplicate
commits its name span even though the row is refused. Rust still
publishes typed children and checks keyframe and launch conflicts.

On compiler 9d7587d8 both targets approved 1,848 of 3,006 sites
with 1,158 residual. The installed parser matched all 140 declaration
captures and passed 168 integration tests. Wasm covered 47 heads,
six timelines and eight short loans. A leading blank line initially
gave 27 where the new probe expected 26. The lexer suppresses that
line. Checked EOF there and separator 26 after an identifier. All
81 parity tests passed and the eight new mutations were rejected.

## Signature callbacks

K owns the parameter loop, duplicate detection, delimiter choices and
function body dispatch. The scratch parser loans a spare parameter
pair before each step and publishes a typed parameter only after the
type and refinement children succeed. The first installer run failed
its unique marker assertion on action. Removing the old action before
installing both new callbacks fixed that overlap.

The 54 signature captures matched the installed parser byte for byte.
Wasm matched the same cases including 42 parameter requests, 37
errors and 79 short loans. All 82 parity tests and 168 integrations
passed. Eight new mutations and the two existing mutations whose
selectors needed more context were rejected. Both targets approved
1,863 of 3,025 sites, leaving 1,162 residual. Child types, refinements,
expressions and action bodies still call other Rust grammar methods.

## Nineteenth merge

The 14:58 UTC fetch still pointed to 3b5476346. At e03ed7bd3
the 105-source graph and standalone file both approved 6,873 of
10,825 sites, leaving 3,952 residual on each target. All 115 paired
traces, 11 parity tests and 29 assembled mutations passed. The root
check continued into the group suites.

The separate base 006 lexer replay at 39a698bc3 matched 17,332 native
and Wasm cases, 1,641,450 raw tokens in Wasm and 168 integrations.
All 52 shards came from a separate base 006 run with byte-identical
vectors. Also passed 62 parity tests, 25 mutations and four Wasm unit
queries. Both targets approved 650 of 1,138 sites with 488 residual.
The full cursor check at that revision passed 78 parity tests, 372
mutations and 168 integrations. Both targets approved 1,796 of 2,943
sites with 1,147 residual.

## Plain blocks and token descriptions

The original Wasm probe for invalid line mode 4 returned [0, 0]
instead of [4294967295, 0] after the first indent change. Preserved
the line ABI and added cs_p_indent. Plain block and required block
callbacks now share that entry. K also renders standalone token
descriptions and duplicate messages using the ordinary parser printers.

The installed parser replayed all 145 expectation vectors and ten
duplicate vectors byte for byte. Wasm matched 22 descriptions, ten
duplicate messages, 69 indent probes, five required block cases and
37 short loans. All 83 parity and 168 integration tests passed. The
targeted runner initially matched nine names including printed_type.
All eight new mutations, printed_type and the older body_empty
selector with additional context were rejected. Both targets approved
1,878 of 3,043 sites with 1,165 residual.

## Publishing named declarations and partial files

K selects the original row on duplicate names, including the single
members slot, and decides whether to keep the file after recovery.
Normalization and the launch selector callback still belong to their
respective groups. The installed parser matched the 140 declaration
captures and 128 deferred-call captures. Wasm covered 128 conflict
probes with prefixes, case and multibyte names and 24 publication
choices. All 84 parity checks, eight new mutations and 168 integrations
passed. Both targets approved 1,882 of 3,052 sites with 1,170 residual.

## Joined function and action signatures

cs_p_typed_header joins cursor, decl and expr directly. The first
verify reported LSR0105 at line 16149 because the compiler required
a return after an unconditional loop. The first focused run passed
two of three tests. Correcting the expected upper word of binary64
negative one to 0xbff00000 fixed the success probe. The joined module
then verified 6,926 of 10,901 sites with 3,975 residual. All 14 joint
tests and the eight new mutation checks passed. The cases include
typed and bare parameters, action and function bodies, refinements,
duplicate name and type errors, and short loans for rows, parameter
pairs, bounds and error messages.

## Twentieth merge

The expression group supplied its audit response and evidence at
49a000de2. It reports 329 parity tests, 22 targeted mutations, 32
sampled mutations and 168 integrations. The new group evidence covers
the ternary percent, adjacency, template rollback and retired else
cases. The lead checked the published base and ledger again. The
group's production K is unchanged from the prior join. Three parser
rows covering 2,293 normalized lines returned to complete at rung 3.

## Cursor mutation audit at f5cb858a3

Used kmutate with seed 1, max 5 and jobs 1. Each generated source
ran the focused cursor check over the committed vector fragments.
All five signature mutations and all five node mutations failed the
tests. Two statement and four branch mutations were refused. One
surviving statement change and one surviving branch change cannot
alter a result. The inner statement parser never returns the depth
error, and the branch fold always receives a valid index and four
cells at that call. See mutation-survivors.tsv. Two malformed
statement windows and one short match slot loan needed more tests.

Both forms of the 105-source twentieth join approved 6,926 of
10,901 sites on native64 and wasm32. The 3,975 residual sites retain
checks. The 115 statement traces matched, all 14 parity tests passed
and all 37 joint mutations were refused. The passing tree, members,
walk and cursor runs in the earlier base 006 check remain scoped to
39a698bc3. The nineteenth tree, members and walk runs are separate.

## Mutation selection before compilation

The runner now checks uniqueness for the whole sweep and the matching
test family before the first compile. It reuses each family's source
for all its mutations. Compared the generated programs byte for byte
with the prior selection algorithm on the 420 cursor mutations and
37 joint mutations. All matched. An invalid second selector stopped
preparation before compilation.

### Expression effects and adversarial windows

The expression owner advances counters while it parses. Its side
record tags are local to expr. Copying that log into the cursor
unchanged would treat a deferred call as a binding. cs_p_expr_effects
splits one suffix into map entries, pending calls with their block
context and repair text handles. Publish the three lengths together.
On retry discard all words beyond the old lengths. The 88 cursor
tests passed in the three execution modes. Wasm matched 12 effects
in the two contexts and six capacity refusals. All eight new
effect mutations failed their assigned tests.

At f5cb858a3 a sample of five mutations in each of signatures,
nodes, assembly, statements, branches, matches and side produced
29 refusals, six survivors and no timeouts. Two are equivalent
on reachable requests (see mutation-survivors.tsv). New tests
exercise both disjunctions in the token window, early EOF,
short pattern storage and an invalid map tag. The original
scratch selector matched existing window tests too and failed
its count assertion. Select the five cases by full name.

### Joining authored list bounds and retired default arms

A parsed numeric value loses the distinction between 3 and 3.0.
The type grammar needs the spelling. The declaration token loan
copies number bytes from their raw offsets and keeps the decoded
text of other tokens. A joint test parses limits 64 and 4294967295,
rejects zero, decimal and overflowing bounds, and forces a text
capacity error. Another test starts with the bytes of an else arm
and checks both text ranges after the cursor imports the expression
log. All 16 joint tests passed across the three builds. The three
new route mutations were rejected. Standalone verification approved
6,971 of 10,979 sites with 4,008 residual.

The five targeted window mutations failed on both the 87-test
snapshot and the 88-test one. The five bound mutations failed
on the 16-test join. Preparation resolved all 433 cursor and 45
joint selectors. The cursor slice with expression effects approved
1,915/3,106 sites, leaving 1,191 checked at runtime. See
lead-evidence.json for the program hashes and selected failures.

## Twenty-first join at a8f5b5be5

The 15:38 UTC merge at 49a000de2 had no changes. Standalone and
imported forms built for both targets with identical approval counts
of 6,971/10,979. The increase of 33 residual checks since 5ac49c619
accompanies the additional text and token copies and side record
writes. All 115 native and Wasm traces matched, all 16 joint tests
passed and 45 mutations were rejected. The older base 006 check at
39a698bc3 passed expr, then decl. Decl reported 2,115 parity tests,
52 rejected mutations, 168 integrations and one million generated
inputs for each of 20 parser entries. Expr reported 316 parity tests
and one million generated inputs per entry across 38 methods plus
one million byte inputs. The updated lead evidence records these
as older group stages.

The twentieth tree comparison repeated the 28 passing tests and the
same three stock and installed failures. Retired that superseded
aggregate after tree finished with exit 0 as the shared disk approached
capacity. The same upstream is in the twenty-first run.

## Replaying sampled changes at 306ec141c

Across the initial seed 1 samples in the lead revisions, kmutate
tried five changes in each of 27 production files. The generated
debug_ranges table had no candidate. Of 135 changes, 111 failed
a test on the first attempt and 24 passed. Four were equivalent
on reachable inputs. See mutation-survivors.tsv.

Ran oracle/audit.py over the current lexer and cursor, then again
after each of the other 20 changes in an isolated copy. The former
local ASCII whitespace predicate now calls the base. Simulated the
same loss of codes 9 through 13 at that call site. Tried changing
each of the two disjunctions on the statement window line separately,
bringing the replay to 21 runs. All 21 failed a named test. The two
unchanged programs passed 62 and 88 tests respectively. The list
of failing tests is in lead-evidence.json. This bounded sample leaves
other possible mutations untested.

## Full check at 39a698bc3 on base 006

At 16:25 UTC the combined check exited 0 with compiler 9d7587d8
and reference fa6a2bcc. The evidence file includes the seven
fresh group results and the lexer run. The two build forms approved
6,821/10,762 sites, leaving 3,941 runtime checks. The graph matched
115 actions. All 11 parity tests and 29 assembly mutations passed.
For the lexical comparison, the generated programs matched 52 cached
parity shards from the independent base 006 check. All 62 focused
checks, 25 seeded changes and 168 integration tests passed. Native
and Wasm agreed with Rust on 17,332 inputs. The stock CLI failures
remain recorded in the tree comparison.

The nineteenth cursor passed 81 tests, rejected 396 mutations,
matched 117 trees and passed 168 integrations. Its 1,848/3,006
approvals leave 1,158 residual sites. This older aggregate was
retired after the group succeeded. The twenty-second and
twenty-third merges were up to date at 49a000de2. Rebuilt and
compared the ledger, both forms, shared fields, assembly, group
list, test inputs and pins with a8f5b5be5. They matched, so these
revisions share the same running combined check.

## Joining pending calls to resolution

The expression builder records a method inside its enclosing free
call before it records the outer call. File close needs a stable
partition into free calls then methods. cs_p_collect_calls retains
the original indices and block flags, rebuilds edits from the
argument list and closing cursor, and relocates replacement offsets
while copying each payload. The counts commit together. The joint
test follows length(x.length) + length(y) through the lexer, expression
log, partition, edit selection and deferred diagnostics. The second
test covers invalid list IDs, busy state, tags and short loans.

The first test build reported LSR1003, aliasing conflict on plans,
because the empty key loan shared storage with the output. Borrowed
an empty token prefix instead. All three builds then rejected the
second fixture's expected buffer. The expected bytes omitted the
closing parenthesis that begins the second independent replacement.
Checked both seven-byte segments and corrected that fixture. The
first mutation preparation stopped at “collect_free, 2” because
a separate ABI projection also computes the method count. Used
the adjacent return line to select the intended assignment.

The aggregate verified with 6,997 of 11,036 sites approved, 4,039
residual. All 18 joint tests and the 14 new targeted mutations passed.
The preflight selected all 59 mutation families. The K partition
is exercised by the joint parser tests. The installed Rust adapter
still supplies separate call lists to the K resolver.

## Twenty-fourth merge at 74a884c05

The updated view and walk groups landed as bb7b2a89f. Checked
the new staged view base comparison independently. All four files
matched snapshot 006. The 59 mutation selectors still resolve to
the intended joint tests. Walk supplies 1,198 rejected changes and
ten surviving changes with explanations. My initial set comparison
lost two rows because back and offset have the same literal change
on the same line. Matched each explanation to one row using the
source fragment and substitution, preserving multiplicity. These
sweeps are group evidence. The two rows keep their existing rung.
There are still 49 complete, four partial and 40 untouched files.

## Generated lexer observations and omission tests

The seeded run on compiler 9d7587d8 compared 1,000,000 sources,
792,153 with lexer refusals and 934,674 individual diagnostics.
Both scanners also agreed with Rust UTF-8 validation on the first
invalid byte for a million byte arrays. Valid strings include control
characters, all initial byte values mapped to Unicode scalar values,
nested templates, line continuations, long numbers and indentation.
Malformed arrays include all 256 literal byte values. The test
compares the private raw token index, which the public API hides.
Only numeric and ASCII candidates go to split_unit_number directly.
The separate raw and logical scans include non-ASCII text.

The first instrumented Rust binding build failed E0425 on OMIT in
the generated module. Qualified the scratch switch with crate::.
The normal run and the 48-input control passed. All 17 calls used
by the lexical adapter were necessary. Suppressing one at a time
returned a default value from the binding. Fifteen trials produced
a different observation and two broke the installed adapter's own
assertions. The final script checks the name of the suppressed call
and the failure location, and disables core file creation. Changing
the fault selection preserves the generated input sequence.

The installed and original scratch crates linked against the exact
Cargo-selected motion archive with release LTO disabled. This host
is Linux x86-64. The Apple linker was not exercised here.

Both forms of bb7b2a89f built for native64 and wasm32 and approved
7,003/11,053 sites with 4,050 residual. The 115 action traces matched.
All 18 joint tests passed and the 59 changes were rejected by their
named families. The separate million-input run uses the installed
lexical source and binding from the complete base 006 run with the
newly rebuilt release dependencies. The root check now builds these
probes in its own fresh workspace after the regular integration.

## Release profile correction

The twenty-fifth combined check failed in tree/oracle/link.py:27
and members/oracle/driver.py:21 with “failed to get bitcode from
object file for LTO (Can't find section .llvmbc)”. The root shell
exported false for Cargo release LTO. Both drivers explicitly ask
rustc to perform thin LTO. The root group subprocess now supplies
thin to these two Cargo builds. Rebuilt both release dependency
sets in new targets from their respective captured workspaces
and linked the unchanged drivers. Both succeeded. The tree fuzz
driver also ran to completion. The lexical probes still link
ordinary object code with LTO disabled.

The twenty-first cursor check exited 0 after 88 parity checks, 117
trees, 433 refused mutations and 168 integrations. Its evidence is
in cursor/evidence.json. The twenty-fourth tree replay repeated the
same three stock and installed CLI failures and matched 28 passes.
Both superseded outer drivers were stopped between groups under
disk pressure. Their results are scoped to the completed stages.

## Omitting installed cursor calls

The first audit ran two private parser drivers and the installed
Cargo tests. It detected 53 of the 64 cursor bindings when each
was replaced with a default result. Seven of the other eleven
were never reached and four were reached without changing a checked
result. An omitted declaration completion stalled the match probe.
The repair probe detects the same omission with a Rust assertion.

Added observations for leaf values, addresses, geometry, edit
planning, a misplaced property, fresh option binders, platform
keys and hints. Replaying only the three targeted drivers now
detects every omission. On the cursor library from a8f5b5be5,
34 changed bytes or records and 30 triggered a Rust panic. The
undisturbed results all matched stock. The audit uses one process
per trial and checks that the target binding was reached. It
compares Rust and K outputs independently of the 433 K mutations.
The script is a separate command after cursor/check.sh.

## Compiler 91ed8193 at 58f3b25ee

[observed] The first verification at 17:18 UTC ran during rollout
and failed certification with 4,168/11,055. The checker executable
was rebuilt at 17:19:45. A second invocation with the same joined
source approved 7,005/11,055 with 4,050 residual. The imported graph
agreed. Both forms built for native64 and wasm32. The 100/123
record experiment passed all 100 parity tests again and built on
both targets. The other 23 records still use bool or nested fields.
A three-module test passed a CsSpan to a function in one file and
returned a CsSpan across files. The caller checked the original line.
The new expression shorthand and suffix interface is in PLAN.md.

[observed] One check.sh bench run with this compiler, 900 bytes
and 158 tokens, alternating the first Rust and K calls. Each sample
measures 2,000 calls in microseconds on the shared Linux host while
the corpus and joint mutation tests ran. Peak requested heap remained
25,070 bytes in 85 allocations for Rust and 189,228 bytes in four
allocations for the K driver. Stack usage is excluded.

```csv
workload,sample,rust_us,k_us,repeat_rust_us
forma-starter/lex,0,23073,37086,24026
forma-starter/lex,1,23512,37192,24610
forma-starter/lex,2,23634,37484,24016
forma-starter/lex,3,41508,37500,25891
forma-starter/lex,4,27043,42403,27106
forma-starter/lex,5,35706,41961,29231
forma-starter/lex,6,26359,42578,26329
forma-starter/lex,7,24320,40668,25539
forma-starter/lex,8,26233,41815,26175
```

[observed] Median paired K/Rust was 1.59, range 0.90 to 1.67.
On sample 3 the repeated Rust measurement dropped from 41,508
to 25,891 microseconds. The medians for the initial Rust, K and
repeated Rust columns were 26,233, 40,668 and 25,891 microseconds.
These measurements cover the lexer boundary alone.

## A comment at the end of an unclosed group

[observed] The first generated cursor replay differed at case
1246. The minimal source `{//}` starts a brace group. The comment
owns its final brace. Rust reported an unbalanced tree. The K
public query agreed but cs_measure_edit_geometry treated the last
byte of the comment as a closing leaf. That made the exact round
trip flag true. The raw token intervals already tell us whether the
first and last children occupy a single byte. Lending these rows to
the geometry call fixed the mismatch without rescanning the input.

[observed] Added five Rust comparisons and a mutation that removes
the last token width check. Regenerating trees.lsrk first failed the
fixture comparison against the previous 117 trees. Refreshed the
compressed Rust data. All 88 parity tests, both targeted balance
mutations and all 122 Wasm trees and geometry reports then passed.
The installed adapter reproduced all 64 omission failures. The
new cursor generator passed one million cases on 91ed8193 with
17,768,127 leaves, 1,848,342 nodes and 496,809 partial parse
refusals. Both this generator and omissions.sh are now in the
cursor check. The Debug comparison observes the parts of the
partial parse that Rust prints, with no claim on opaque fields.

## Compiler 335a4d45 and shared records

[observed] The pin moved at 19:45 UTC while the tree check ran.
Merged b6a8643bd7. All 123 isolated readers passed. Constructing
each record with typed arguments and checking every scalar, including
the nested fields, passed 123 three-arm checks. Both target builds
succeeded. The joined graph uses 17 distinct records of the 123.
Its native and Wasm builds agree on 7,014/11,068 approved sites.

[observed] Repeated the CsFlag import from the original experiment.
A public sum import is still outside the supported surface, LSR0203.
Passing Slice[CsMark] to a sibling with an active boolean field
fails LSR1003. A single CsMark can be imported. The schema therefore
keeps the existing storage layout and imports all used records. The
full join also tests every record even when unused by the landed
groups. The 48 sums and private functions remain local. The new
private operation arguments cannot accept the typed capturing Rust
callbacks used by the remaining parser stages.

[observed] The full cursor check at 1f1d42eb45 on 335a4d45
approved 1,924/3,119 sites with 1,195 residual. Its 88 parity
tests, 434 mutations, 122 Wasm trees and geometry reports and
168 integration tests passed. The one million generated partial
parses, lossless scans and geometry comparisons reproduced the
91ed8193 counts. Omitting each of 64 installed cursor operations
produced 34 output differences and 30 panics, as before.

## Lexer measurement on 335a4d45

[observed] The same 900-byte forma-starter file returned 158 tokens
in the release builds. The table shows microseconds per 2,000 calls
with the first pair alternating order, followed by the Rust control.
The combined lexer check was running on the same host.

```csv
workload,sample,rust_us,k_us,repeat_rust_us
forma-starter/lex,0,25121,44441,21793
forma-starter/lex,1,21293,40329,20930
forma-starter/lex,2,22745,34358,22278
forma-starter/lex,3,25315,33454,25530
forma-starter/lex,4,27306,42802,24987
forma-starter/lex,5,25715,46751,29133
forma-starter/lex,6,25265,40780,25220
forma-starter/lex,7,18746,39930,20097
forma-starter/lex,8,25074,37250,20813
```

[observed] The median paired K/Rust ratio was 1.61, ranging from
1.32 to 2.13. The column medians were 25,121, 40,329 and 22,278
microseconds. The trace build recorded 189,228 peak requested
heap bytes in four K driver allocations and 25,070 bytes in 85
Rust allocations. The K library used the driver loans. These
figures omit stack space and do not measure a complete parse.

## Complete combined run at 1f1d42eb45

[observed] On Linux x86-64, compiler 335a4d45, Exact3 fa6a2bcc,
base 006, the root check exited zero with fresh reports for seven
groups. The 105 sources were the same across the last four merges.
Verification, release builds and the imported graph agreed on 7,014
of 11,068 sites. The 4,054 residual checks remain at runtime. Both
ABIs matched 115 action traces. The assembly suite passed 18 tests
and caught all 59 mutations. All 123 record readers passed.

| Group | Three-arm tests | Selected comparisons |
| --- | ---: | --- |
| lex | 62 | 17,332 native and Wasm vectors, 25 mutations, 17 omissions |
| tree | 70 | 70 Wasm parity tests, 68 early returns detected |
| members | 567 | 65 negative tests, 38 targeted faults |
| walk | 31 | 1,000,000 spelling comparisons |
| cursor | 88 | 434 mutations, 64 omissions, 122 tree and geometry cases |
| expr | 382 | 82 audit comparisons, 1,200,000 mixed inputs, 38 million direct calls |
| decl | 2,115 | 52 rejected faults, 20 skipped calls detected |
| view | 4,299 | 4,072 Wasm requests, 52 mutations, 34 skipped calls detected |

[observed] The lexer saw 1,641,450 raw tokens, 1,174,578 public
tokens and 4,756 diagnostics. All 52 shards ran from scratch on
335a4d45 while the group checks were in progress. This produced
2,439 passing batches. The combined check regenerated identical
case bytes, verified every shard key and reused their passing
logs. The generator matched one million UTF-8 inputs containing
792,153 refusal cases and 934,674 diagnostics. The additional
million malformed inputs agreed. The installed lexer passed 167
contract-syntax and one contract-validate test. The same suites
run against several adapters and are counted once per adapter.

[observed] The tree CLI comparison again found 28 passes and
three failures with equal diagnostic hashes. The affected tests
are plain_plans_keep_their_wire_image,
contextual_attributes_are_refused_elsewhere and
miswiring::a_template_location_names_its_path. These remain
failures in stock Rust. The view group separately diagnosed
18 inputs where reference execution stalled. None counts as a
matching successful parse.

[inferred] The landed work still cannot replace the entire crate.
Typed child scheduling, file finalization and expansion depend on
unlanded groups. Storage loans, tree row IDs and publication
boundaries do not provide the missing operations. The ledger
therefore retains four partial source rows and 40 untouched files,
including all 12 test rows.

## Action control in the joined parser at 26d85b6c88

[observed] The lead cursor already chose the next block item,
folded branches and committed match rows. Its fresh statement entry
stopped at the if or match keyword. In 2c4070ab40 cs_p_action
drives those children through the expression, statement, name,
pattern, view and tree implementations. The older cs_p_action_line
continues to return a request to callers with their own drivers.
A nested collection write still needs an external action context.
The new entry returns status 201 and tag 11 without publishing any
state. The mixed Rust file parser still owns typed callbacks. Both
source rows remain partial.

[observed] The K arena holds the suspended controls. There is one
slot for each active parent, including an isolated slashdash item.
An elif chain appends triples in the shared stack. Closing it walks
those triples backwards and restores the original statement depth.
A disabled branch discards the child tree and both logs while
retaining token progress and completed events. A disabled Option arm
keeps its body list. The Rust closure captures those slots even when
its side tables are temporarily empty. A disabled pattern arm has
no entry in the published arm list.

[observed] Compiler 335a4d45 accepted the private arena with nested
CsParser, CsTree and boolean fields on native64 and wasm32. No arena
pointer crosses the ABI. The first graph build certified 7,065 of
11,162 sites on both targets. The 4,097 residual sites keep their
runtime checks. Relative to the earlier graph the cost is 94 added
sites, including 43 residual checks. Seven short-loan trials on a
nested conditional, match and conditional checked all 24 state words
before retry.

[observed] The focused check replayed 87 branches and 91 matches
from the cursor capture, including 102 refusals. The checked
projections include arm order, body lengths, some bindings, source
spans, disabled event counts, cursor progress and diagnostics. The
complete row, cell, edge, byte and log prefixes matched between Wasm
and native on those cases and the earlier 115 statement requests.
The original parser supplied the projections. The comparison of all
initialized bytes is between K targets.

[observed] Of 14 new seeded faults, control_else initially passed.
It changed the count received by cs_p_else_close. The lexer omits
an indent for an empty source block. Supplying an adjacent indent and
dedent directly reached the missing refusal and rejected that change.
The joined positive run then passed 24 tests on all three engines.
The seed 1 sample of five kmutate faults in cursor/assembly.lsrk,
from 1,114 candidates, rejected all five with no timeout. The
sample touched lines 21, 70, 315, 599 and 635. It used the joined
tests before the extra synthetic empty-block case.

[observed] The initial seeded native replay used the Rust parser
with the same private probes as the last combined check. Over
1,000,000 generated inputs (279,293,648 bytes) there were 242,883
conditional roots, 46,266 Option matches, 44,543 multi-arm matches
and 666,308 refusals. The largest published tree had 125 rows.
The generator chooses one to eight levels, intersperses disabled
siblings and varies incoming depth. It checks final position and
depth, root kind and span on success and the ID, message and span
on failure. The Rust projection combines the two match variants.
This comparison does not reconstruct the complete nested Rust AST
or test collection writes. It adds no coverage claim for a Rust test
file. See oracle/nested.rs for the grammar and seed.

## The syntax lease on compiler 335a4d45

The document check imports one sibling, exercises the complete File
layout and drives edit publication without crossing an ABI with an
arena. The separate oracle/inspection.py runs all shorter output loans
on a tree with a function, two statements and an attribute. It checks
the entire projection, including the two occurrences of the same
expression. Five seeded faults per file were refused in each of
document.lsrk and cursor/inspection.lsrk. The first document run missed
end-of-diagnostics reads and an exact-capacity row guard. A longer edge
prefix and a file with no room for its header now exercise them.

The initial aggregate proof count in b342c8a40b stopped at
`AssertionError: (11914, 11892, 16)`. Six additional calls take
constrained arena parameters. The local checker creates a precondition
site for an arena length even where no explicit requires clause
appears. Count each call once if it has either constraint. On
1198a7ef0b, the sibling graph certified 7,431 of 11,892 and the
standalone join certified 7,443 of 11,914. All 10 extra residuals
are caller preconditions. Residual runtime guards remain enabled.

The linked parser produced 120 trees in 293 statement traces. Native
and Wasm agreed on 279 statements and 256 expressions, including
the lists of direct children. A separate standalone native run
accepted 333,692 nested trees and matched 666,308 Rust refusals.
The installed occurrence table matched one million sessions and
one million CST and partial-parse comparisons. No source-to-File
coverage is inferred for open child grammar requests.

## Refusals and hidden names

The first diagnostic test held a read loan on the error ID array
as a zero-length edge slice. The compiler rejected the simultaneous
write with LSR1003. A separate empty edge loan fixes the test.
As a cross-check on ownership, the caller overwrites the message
bytes immediately after each cs_error_record call. Both messages
are still available from the published result. The Wasm replay
also copies 69 captured refusal codes, messages and source sites
through the same operation.

The first version of cs_parse_finish tried to append a type-146
tree row and failed the partial-file parity test. The schema generator
in tree/oracle/schema.py excludes parser results. CsParseReply is now
a K value borrowing the error and hidden ranges, so the existing tree
schema stays byte-identical. Partial publication uses the same generation
as the File. The tests cover the original root, a withheld lexical root,
an absent parser root and an attempted second completion.

A seeded fault accepted a list range as a hidden component name.
Another treated the NameSpans row as a hidden declaration. Added
wrong-kind and out-of-range name checks to the focused test.

## Checking base 007

The first grouped run with 1198a7ef0b reached members after tree
passed. members/oracle/base.py stopped at its assertion comparing
vendor/base/SNAPSHOT with the latest release. refresh.py reported
four matches against 007. It compares the K files and left the
older 006 marker untouched. All four files are identical in both
releases. Updated the marker and moved the members check ahead
of the first compiler invocation as well. The combined check now
also runs the separate recovery and projection replays.

## Compiler 3214567e and steps

The pin changed during the tree part of the dfbe50b326 run. Its
previously checked siblings and all 73 assembly faults are historical
observations only. Merged e8e8008207 and joined 128 sources in
2e2891d0f3. The steps group added six parser files. All host results
still use the same schema. The linked graph approved 9,011 of 13,626
sites, the standalone input 9,023 of 13,648. The same 22 caller
preconditions and 10 residuals explain the difference. All five
executable shared modules retained their individual approval counts.
The record module contains no executable sites.

The checks invoke laser test once per entry. Positive replays require
success, mutation probes check for the specific failure, and no
imported module is counted as a test entry. The 293 statement traces
and 120 live projections match the previous compiler byte for byte.
The public records and slices have numeric fields. The new private
unsigned payload option cannot cross the module boundary. Fixed
arrays of nested records cannot replace the dynamically sized tree.
The published lease layout stays unchanged.

## December 16 source reader and retained files

The lexer, parser, step parser and normalizer can now run from the
same K import graph through shared/source.lsrk. The vendor script
takes the transitive closure of two K entries. The test lends small
fixed arrays to both generations. Its first Wasm build exceeded the
64 KiB frame limit. Reducing test scratch let the normal linker and
three-arm test run unmodified. Callers choose their own slice sizes.

The first run compared 108 source projections to parse_source at
source ID 47 in Rust, including list and location counts or the first
diagnostic code, message and coordinates. Five refusal checks cover
unknown productions, malformed UTF-8, growth and generation reuse.
For these inputs normalization leaves the raw content unchanged,
checked through the cleared-file comparator. Its own 19 Wasm probes
also vary span occurrences, source map ordering, design and package
designs, numeric bits, redirection and expiry. The parser.rs claim
stays partial. Whole-file recovery, component and other production
integration still need work.

## From member syntax to selected component bodies

The reader now stores declaration types in postorder, lends action
blocks their own event prefix and builds nested child lists using
an explicit arena of parent frames. Component expansion also uses
frames. It shares authored operands, attaches declaring instances
to fresh elements and checks the whole suffix before sealing a view.
The source test compared 140 normalized projections or first errors
with pinned Rust and checked six refusal and component cases and
six expansion cases. The native, sanitized and Pilot replay passed.
This comparison includes the raw versus normalized equality result.
An empty node can disappear during normalization, so the oracle
computes that bit independently. These are projections, not a deep
differential of every child. Unsupported forms still return 4.

Two early failures were informative. A retired list type parsed
without its error until the type converter retained the recovery log.
A large Wasm probe frame ran past the stack when the new type and view
paths were reachable. Lending normalization scratch at the test entry
fixed the trap without changing the production storage contract.

## Calls, launch lines and typed arguments

The reader resolves free calls and methods after collecting all file
declarations. A disabled action cannot shadow a built-in. Launch
duplicates use the step parser's key including the optional HTTP
method. The 183-source suite adds these cases and input declarations
to the earlier projections. A separate Rust projection compares the
leftmost operand of the first element in full and typed expansion,
including instance ID, wrapper depth, name and coordinates. Four
larger cases exhausted 2,048 normalization words. Lending 8,192
words at the Wasm boundary passed all 14 probes, including forwarding
through an intermediate child. Narrow-storage refusals stay covered.
The first substitution loop failed its Lean cutpoint check. Extracting
the environment lookup and adding the terminal status after the loop
cleared both verification and the release build.

## Expansion refusals and action scopes

The checked view builder accumulates refusal IDs in walk order,
skips refused uses and preserves their valid siblings. Six messages
including a repeated child, a self-cycle and an indirect cycle
matched Rust in text, location, count, surviving view length and
instance count. Direct action calls keep caller and callee scopes
separate. Sixteen comparisons exercise colliding parameter and local
names, first with the checked call body and then with caller hygiene.
The probe checks action-owner references after each replacement.
This covers straight-line direct calls only. Nested calls and branch
hygiene still return the unsupported status.

## Slate declarations

The reader now resumes the expression group's type and enum grammar
at each field. Type scratch is separate from the duplicate-name
table and disabled fields restore the parent cursors. The first
diagnostic preserves the grammar's code and original coordinates.
Comparisons include shape, enum, field and variant counts. Adding
the count loop to the Wasm export failed the Lean cutpoint check.
A helper over one declaration list verified. The older fixed component
projection needed four additional zero counts. The rerun matched 205
Rust projections and retained the expansion comparisons.

## Target agreement and evidence collection

The final Slate run passed five native, sanitizer and Pilot tests.
Both release builds approved 6,497 of 9,263 sites, leaving 2,766
runtime checks. The Wasm module was 802,043 bytes. A native replay
of all 253 inputs matched status, summary and text bytes. Flipping
the final byte of a scratch trace failed at case 252, byte 1023.
Changing any of eight source report counts in isolation prevented
the consumer summary from being accepted. The joined driver expects
normalization evidence in its isolated target alongside the grammar
groups. At 03cc742837 normalize/check.sh still stops after the
comparison, before generating evidence.json. This prevents a full
combined evidence claim on that revision.

## Consumer file sample and fault injection

The first probe had a fixed 96-row raw document and 69 logical
tokens. Of 60 Contract sources at most 480 bytes in the pinned
contract directory, 18 matched, 40 exhausted storage and two
returned an unsupported declaration. With larger caller loans
51 matched and nine needed grammar work. Integrating mutation
declarations, match name spans, conditional and keyed iteration
nodes, continuation attributes and the original numeric token
spellings brought all 60 into agreement. The bounded-list grammar
needs the actual digits, even when the numeric bits already exist.
The fixed unsupported conditional test moved into the positive
Rust differential. A view match still tests the pending response.

The 104 files larger than 480 and smaller than 3,584 bytes gave
24 matches, 48 capacity replies and 32 pending productions with
the same storage. A match here compares the selected normalized
fields and first diagnostic. No complete source corpus claim.

On compiler 3214567e, kmutate seed 1 rejected four equality faults
at lines 23, 62, 78 and 100 and three expansion faults at lines
223, 342 and 725. These samples cover the lease length guard,
clearing policy, traversal, number comparison, propagation of
argument failures, operand-list bounds and body publication. The
samples used the release Wasm comparisons on isolated vendor
copies. They do not measure mutation coverage of the whole module.

In scratch/fresh/source7.log the compiler 3214567e build through
d82a7b697f passed 5/5 native, sanitizer and Pilot tests. Both
release targets reported Lean 6,636/9,491 and 1,298 elided and
2,793 emitted checks. The Wasm probe was 814,314 bytes. The
278 Rust projections include all 60 small Contract files.
Six storage or component controls, six expansion controls, 14
operand paths, six ordered errors and 16 action probes brought
the native and Wasm byte comparison to 326 results. The separate
consumer log check and the 152-source ledger both passed.

## Route declarations on the document lease

The reader answers the declaration parser's expression and attribute
requests with document IDs and resumes at its checkpoint. The first
driver needed an explicit final return. The first release test hit
the Lean cutpoint limit in the probe, so the route comparison now
lives in a separate function. Two cases initially returned 2.
Parent indices are optional usize rows (kind 180). Resuming by
resetting the entire parser also reused expression occurrence
numbers across attribute lists. Resetting the cursor alone and
publishing parent rows fixed both. All 294 Wasm projections passed
in scratch/fresh/route3, including 16 route inputs. The oracle checks
path bytes, counts of rows, table fields, parameters and guards,
redirect status totals, name and extent counts and the first error.
It does not compare the spelling of every field.

## Resource declarations and normalization errors

K requests and publishes a target, argument list and expression
children, preserving the original argument count as an optional
usize row before appending context. Paging and placeholder targets
keep their own locations. Eleven tests initially hit probe code 12.
The probe wrongly expected a blank generation on all normalization
errors. A known external source without a type returns a diagnostic
lease, with the file withheld. The probe now checks that invariant
and compares the first normalization error just like a parse error.
The 32 new cases include nine additional explicit shapes covering
successful normalization, including two pagination signatures.

All 326 Wasm projections matched the pinned Rust oracle in
scratch/fresh/resource2. On the larger sample 34 matched, 53
requested additional storage and 17 still need more productions.
The resource projection folds each source name length, argument
count, identity boundary and ordered optional clause flags.

## Expanding branches and loops

Added cs_expand_checked_regions alongside the existing checked
operation. Region tags are assigned on descent. A conditional
retains its first list while expanding the alternative, including
an empty list. The frame restores the caller's instance before
moving to a sibling. A keyed loop with a nonempty substitution
environment still returns 4 to avoid capturing the item or index.
The seven inputs in scratch/fresh/expand_region1 compare preorder
visits, child counts, tag and instance pairs, conditional operand
spellings and index presence with Rust. All seven passed on Wasm.
The additional owner array uses tag minus one as its index.

## Release replay and typed source lines

scratch/fresh/source8.log through dab7b6235e passed seven of seven
native, ASan/UBSan and Pilot tests. Both release builds report
7,464/11,024 Lean sites, 1,601 checks elided and 3,484 emitted.
The Wasm probe was 896,523 bytes. All 381 native responses matched
Wasm byte for byte. The consumer log reader checked the new region
count and the combined replay length.

The next 13 endpoint cases bring the source projections to 339,
all matching Rust in scratch/fresh/endpoints1. Profiles, key bytes
and each word's kind and spelling come from the normalized lease.
The tests include leading zeroes, fractions, non-ASCII text,
disabled lines, duplicate names, unsupported profiles, empty blocks
and inferred resource shapes on both sides of their declaration.
The source_lines seam for parser and migration is about the line
index of the entire input. It stays open independently of SourceLine.

## Caller capacity on the larger files

Repeated the larger sample with the same production sources as
466fea2ea1. The experimental Wasm probe in scratch/fresh/wider
moves 15 fixed test arrays into editable caller slices. With
16,384 elements each, 75 results matched, three needed more room
and 26 reported a pending production. max.js additionally lends
65,536 elements each for raw, tokens, rows, cells, dst and payload
and 60,000 normalization scratch words. Two runs produced the same
log. All 104 input paths and byte strings were checked against
every .contract file under the pinned contract tree strictly over
480 and under 3,584 bytes. All completed projections matched Rust.
These are exploratory Wasm results, separate from the release
native replay. The 26 pending files returned status 4.

| First pending declaration | Files |
|---|---:|
| Component | 13 |
| Keyframes | 5 |
| Style | 4 |
| Collection | 3 |
| Function | 1 |

A pending declaration identifies where the reader stopped. It does
not count further unsupported declarations in the same file.

## Release replay through 466fea2ea1

On compiler 3214567e and Exact3 fa6a2bcc the shared/source-check.sh
run in scratch/fresh/source9.log passed 7/7 tests on optimized
native, ASan/UBSan and Pilot. Both release builds reported 7,580
of 11,254 sites Lean certified. The fail-closed mask retained the
runtime checks. The builds reported 1,628 checks elided and 3,597
emitted. The Wasm probe was 907,329 bytes.

The 339 source projections plus six refusal and component checks,
six expansion controls, 14 operand paths, six ordered errors, 16
action and hygiene checks and seven region cases gave 394 results.
The native replay matched the Wasm status, all 36 summary words
and all 1,024 output bytes each time. The consumer log audit in
scratch/fresh/log-audit accepted the complete logs, including 19
equality probes and five expanded handle probes. It refused all
nine independently shortened source counts. In a separate trace
copy one flipped final bit was detected at case 393, output byte
1023, mode 22. The 152-source ledger agreed with the README.
No group or caller rows were promoted for these focused checks.

## Joined inspection after splitting the fixture generator

The aggregate at 43f7933bf1 passed the joined builds, shared
checks and 394 source replays, then inspection.py stopped with
ModuleNotFoundError for file_data in file_vectors.py. The generator
was run with runpy from the fresh scratch directory. That call does
not add the directory of a plain script to the module search path.
Temporarily adding shared for the duration of the generator restored
the import. The independent replay passed all four tests on optimized
native, ASan/UBSan and Pilot. See scratch/cycle-220/full.log and
scratch/cycle-220/inspection-fix.log.

## Compiler 3214567e and the first sixteen manifests

Cycle 220 accepted all 123 individual record readers and passed the
123-test combined reader. The three nested records and 20 with booleans
keep their original types. The boolean-slice and public-sum examples
still fail with LSR1003 and LSR0203. The next merge at aa4e82d684
brought five more groups, the completed normalization report and
a total of 168 sources. The first release builds approved 12,634
of 18,810 sites in the flat form and 12,622 of 18,786 in the linked
form. The latter uses 18 imported records. The graph reconciler
checked the extra local call preconditions. These counts precede the
expanded row tables. The combined K check of the extended seven-module
graph reported zero diagnostics.

The expansion request needed ten row shapes. The tree group checks
that 202 is absent. Appending types 203 through 207 preserves that
check and every earlier table offset. The lead supplies the expansion
schema at join time and verifies the published reader's K bytes.
The new collection writer keeps a revision-scoped sorted span arena.
When a second key differs only in occurrence it replaces the write
and preserves the earlier key. A failed tree append discards the suffix.

The independent parser package pulls the public operation closure
from the same production sources as the source reader. The parser
is private to K consumers. Loan-based tests use the actual lexer
and expression builder, including capacity at the fold boundary.
A negative numeric attribute copies the minus span, flips only the
IEEE sign bit, extends the end on a single line and updates the same
occurrence. The six new source comparisons include a spaced negative,
negative zero, a fractional value, a reference, a grouped sum and
a sum with a negated left operand. All 345 source projections matched
the pinned Rust reader. The native and Wasm runs agreed byte-for-byte
on all 400 outputs, including expansion queries.

One development run built an old temporary test module while its
JavaScript driver gained a new mode. It reported parser mode 10,
4294967295 versus 0. The independent check now copies both files
to the same scratch directory before compilation. The pinned pair
is rerun together. The first mutation launcher used source in a
non-Bash command and exited 127 before seeding. The corrected runner
sources the environment inside its Bash script.

## Parser, write map and declaration replies

The signed-value, malformed input, nested control, pending call and
child tests passed six of six three-arm tests and twelve Wasm calls.
The document suite passed five of five with 28 Wasm probes, including
nine for expansion rows and collection writes. Initial sampled faults
survived on short frames, the EOF boundary, malformed pending text and
token bounds, the attribute re-record and error return, and malformed
range or dead lease checks. Removed the unreachable short-frame branch
in favor of a static loan requirement. Added invalid phase, truncated
token, malformed pending entry, parser refusal, work-count, inverted
range and expired-generation probes. The rerun rejected three sampled
changes each in children, pending, attribute, writes, document and
source_nodes. The seed was 1 and the limit was 3 per file. This is
a sample, not exhaustive mutation coverage.

The next package adds the declaration, view and steps entry points to
the same generated parser. In the resource test the lexer supplies
the actual token positions. The view owner resolves an alias or
constructs the fallback spelling. The test lends two child handles
and checks the resulting private declaration row. A deliberately stale
child reply returns 403. A short view output returns the next required
capacity and the untouched checkpoint can be used to retry.

## File keyframes on the shared source path

The first production reader stopped at keyframes. The view owner already
accepts the header, selector triples and ordered names. The file reader
now supplies CS_VIEW_VALUE through the expression builder, including
signed numbers, physical units and unquoted-unit diagnostics. Store
each completed attribute in a disjoint loan. Once the view parser has
accepted the block, emit type 179 float rows, type 32 frame rows and
a type 30 declaration. The File uses field 12. Duplicate names are
checked against earlier live declarations. A disabled declaration
leaves no names or occurrences behind.

The Wasm comparison added sixteen inputs, including duplicate attributes
and declarations, fractional and grouped selectors, negative zero in
the earlier attribute fixtures, an unknown unit, a function, invalid
names, nonconstant values and an empty body. The Rust probe calculates
a rolling checksum over frame, selector and attribute counts, the low
and high halves of every selector, property name lengths, expression
tags and the low and high halves of numeric values. Both probes still
compare declaration counts, raw versus normalized equality, diagnostic
location, ID and complete message. All 361 projections matched. The
first focused rustc invocation omitted one Cargo build-output dependency
directory and returned E0463 for contract_syntax. Supplying the full
dependency list from shared/source-check.sh fixed the link.

## Standalone parser replay and constant styles

At 68e0fc859e the source suite passed eight three-arm tests. All 416
native replay results matched Wasm byte for byte. The independent
168-source assembly passed all 24 tests on native, ASan/UBSan and
Pilot in 290.90 s. The parser closure passed seven tests on those
targets and 15 Wasm requests. The document suite passed five tests
and 28 Wasm probes. The full combined run started earlier, on
74cde01727. Its staged standalone consumers predate these additions.

The scratch caller repeated the wider comparison on 104 pinned files
above 480 and up to 3,584 bytes with larger storage loans. Both runs
gave the same output. At 68e0fc859e, 79 projections matched and 25
returned status 4. The first pending declarations were 15 components,
six styles, three collections and one function. No file stopped at
keyframes. There were no capacity refusals, traps or other differences.
In a sample of three keyframe faults, removing the final consistency
guard was equivalent on this private continuation. The two other
mutants and three dispatch mutants were refused. See mutation-survivors.tsv.

The style reader uses two separate frames. The outer one keeps the
spelling and checks uniqueness once the entire body succeeds. The
inner one requests a literal line from the cursor. Reserve one
attribute triple per retained value and reuse discarded triples.
After the last expression write, pack the keys in the unused text
tail and compact the triples into cumulative offsets. No packed key
is live when name publication reuses the tail. The source reader
keeps the original source coordinates for duplicate diagnostics.
The 20 new Rust comparison cases include negative zero, strings,
booleans, timeline names, disabled declarations and rows, unit errors,
CSS syntax and errors that must precede duplicate checking. Compare
the style count and a rolling checksum over style and attribute
spelling bytes, attribute counts, tags and complete literal payloads.
A draft assigned a style error to 130, which the expression parser
already uses for depth. The reader translates it separately at 414.

Nine style-era tests passed on native, ASan/UBSan and Pilot in
170.25 s. The unchanged grammar with separate style diagnostic 414
matched all 381 Wasm source projections in the mutation control.
The wider caller ran twice with identical output on the same 104
files. 84 matched. Of the original six style stops, five now match
and one reached a component. The remaining 20 status 4 responses
start at 16 components, three collections and one function. No traps,
capacity failures or comparison differences occurred.

## Function and action signature failures

The updated style replay passed 436 native versus Wasm comparisons
including untouched output bytes. The sample rejected three changes
in shared/source_styles.lsrk and three more in shared/source_duplicates.lsrk.

A missing arrow, a colon introducing the return type and a bracketed
body reach the signature cursor, which already owns the diagnostic
messages. The source reader now passes those responses through to
the lease. A repeated parameter carries the earlier token for the
message. The diagnostic points to the just-consumed parameter.
An unfinished where clause stays pending. The 16 new cases cover
functions and actions, punctuation, typed and bare parameters,
duplicates, writes clauses and body errors. All 397 source projections
matched pinned Rust. Ten three-arm tests passed in 100.30 seconds.
With extra cursor tracing in scratch, the larger run reached 85 matches
and 19 unfinished. The retired function in camera.contract now reports
syntax-legacy-fn-return at line 22, columns 41 through 42.

## Authored margin spelling and element arguments

The signature release replay matched all 452 native and Wasm results.
All three sampled changes in the function producer were rejected.
One shared/source_members.lsrk change treated missing indentation as
success, including a malformed props header. The old implementation
also rejected an empty section. Replaced that combined guard with
cs_view_open and compared both valid empty inputs and invalid headers
to Rust. A second malformed example covers a braced provide section.

The source reader now forwards platform property names with the span of
both tokens and the dot. It maintains independent positional and named
order when a positional expression follows an attribute. It recognizes
the bare autofocus flag and uses cs_p_unquoted_unit on numeric values.
Margin spelling uses the migration owner's lazy line index. Side rows
carry the attribute token and both ends of the lexical value. On commit
the reader reconstructs the exact source text in type 201 entries and
stores type 174 pairs in NameSpans field 3. The projection compares
the count and a digest over both source spans and every spelling byte.

In the first two attempts a disabled component lost a margin entry.
Rust returned two entries and checksum 981258405. K returned one and
3112390100. Retaining those triples across all view rollbacks then
gave two entries and 129991675 for a disabled view inside a live
component. Rust returned one and 164986856. The top-level discard
retains margin_ranges. The inner case calls skip_member without parsing
the disabled view. Switching to the existing declaration operation
for skipped view, slot and provide sections fixed both cases. The
full 421 Wasm source projections matched, including multiline and
CRLF spelling, Unicode, disabled declarations and invalid syntax.
The two wider runs agreed. 91 comparisons matched and the remaining
13 requests stopped at 10 components and three collections.

## Component tasks

The preceding source revision b9a266b312 passed 11 tests on all
three arms. All 476 native trace entries matched Wasm byte for byte.
All three new sampled member changes were rejected. A separate
source_nodes mutation broke HTML tag selection without changing
the counts in the earlier projection. It needs a spelling comparison.
The combined snapshot passed all 73 assembly mutations and started
the tree group after the 24 positive tests.

The component reader now supplies the task grammar with expression
and duration children. Gate, key, option and duration replies occupy
the same disjoint scratch loan as the resource continuation. At the
first option the parent snapshots its existing name and option lists.
Copy root and mark before lending the mutable frame. The first draft
read both from the active mutable loan and the compiler rejected that
alias with LSR1003. The second draft wrote a type 53 node reference
into the schedule field. The independent Rust comparison caught six
differences, including 3124646051 versus 1301575333 for every(frame).
The schema marks this field 224, a scalar ordinal. Storing and reading
the ordinal directly fixed all six cases. The projection checks the
kind, gate and key presence, action and task names, both halves of
numeric durations, option count, names and columns. All 437 source
comparisons passed after the correction.

The task release passed 12 tests on native, ASan/UBSan and Pilot
in 104.76 s. All 492 native outputs matched Wasm. In two identical
larger runs 93 files matched and 11 stopped at an unfinished production
(eight components and three collections).

The element projection now compares each component's top-level element
tags, positional and child counts, attribute counts, names and the first
three source coordinates. Six examples distinguish bare a from a with
parentheses, attributes, a positional label or a child, and cover img,
div and button rewriting. A hand-written expected tuple initially put
the view checksum before the component count. The independent Rust
and K projections both put it after the count. Fixed that literal,
retained the original count, and reran all 443 comparisons successfully.

## Direct collection writes

Replayed the surviving change to the first conjunction of the
a-tag check against the new element projection. It was rejected
on a() and a with href, including 1714038626 versus 1201580978.
All three sampled changes in the style reader, dispatcher and
task producer were rejected for each of those files.

A direct write pauses the declaration owner at request 2 and runs
the same argument builder as the other commands. Replay with one
child returns the target, operation ordinal and result token.
The reader materializes type 70 and type 186 before appending
the type 51 command. The first combined projection of command
arguments and write metadata hit a Lean cutpoint error at 637
residual sites. Splitting the map traversal from the command
traversal kept all boundary checks and passed certification.

A disabled put followed by a live remove produced 422276666 in K
and 2971810795 in Rust. The Rust action_body closure pushes both
commands even though discarding restores the names and expression
tables. Keep the command rows while restoring the previous side-log
length. Added two more cases including a standalone disabled write.
The 459 Rust comparisons now pass. The projection includes target,
operation, optional result, containing action, source coordinates,
command spelling and argument count. Nested writes inside control
statements still request a child on the standalone statement path.

## Collection declarations and implicit keys

The declaration and write grammars each suspend for at most one
argument list. Both use the same replay function. It takes an empty
reply on entry and one completed reply after cs_p_call_args. The
surviving guard from the first write sweep is recorded against this
shared function in mutation-survivors.tsv.

The reader attaches declarations, writes and implicit reads together
when sealing NameSpans. It consults earlier successful declarations
first and otherwise asks the declaration group for the forward key.
An omitted key yields a member access or the composite key call.
Its binder points at the for keyword and the member points at the
list expression. The read log uses the original expression occurrence.

Twenty focused cases added mapped fields, origin and served authority,
account partition, declaration errors, duplicate names, disabled
declarations, forward references and single and composite keys.
The Rust projection includes table order, spellings, spans and keys.
All 479 projections and 534 native versus Wasm comparisons passed.
The enlarged probe matched 96 of 104 files, including all three
previous collection stops. The eight stops were in components.
All three sampled changes to the collection reader were rejected.

## Element continuations, states and parts

The element header ends before the indent. A separate loop now
consumes attribute continuations, state and part rows before handing
the remaining children to the view stack. The view owner requests
attribute lines and returns each prefixed spelling. Repack keys in
unallocated document bytes after each reply to include the new names.

An early draft split the argument loop before its comma check
(LSR0105 and LSR1005) and tried to rebind a borrowed slice (LSR1013).
The corrected version hit Lean cutpoints in cs_source_state_step
and cs_source_state at 3338 residual sites. Separate key copying and
renaming helpers allowed certification. The first differential run
had ten mismatches. Leaving frame slot 1 at zero produced :A scale
instead of :active scale. Restoring the opening token resolved all
ten. The 505 projections include 26 new state, part, diagnostic and
continuation cases. The wider probe matched 100 of 104 files. Each
of the remaining four has a view match.

## Match views and wider File checks

The view owner receives a 24-word continuation. The source reader
keeps another six words beside it to resume the active arm without
recursing through a K view frame. The first eight differences were
missing named_ident entries. Recording the some binder against the
match keyword restored the counts, including two nested binders.
The new projection checks top-level option names, branch lengths,
pattern variants, qualifiers, bindings, string sets and arm sites.

The former unfinished match probe now checks the full Rust diagnostic
for a bad arm. A heading keeps the separate status 4 check. Six
short document loans exercise allocation failures on a length value.
A sampled change to the physical unit guard is equivalent because
the failed expression status also guards the next write. The
argument is in mutation-survivors.tsv.

The 104 files between 481 and 3,584 bytes all matched the enlarged
standalone probe. Moved its extra storage out of local fixed arrays
and into caller loans for the normal differential run. The same
probe takes small buffers for inputs through 480 bytes. All 637
Wasm source projections now match Rust, including the 164 pinned
files. This is a comparison of selected fields and first diagnostics.
It is insufficient to upgrade an entire parser row.

## Nested statement children

The standalone cursor cannot attach a collection write without an
action span. The source reader now supplies that span and lends the
unused suffix of the action map to the collection grammar. A successful
write replaces this temporary space with the write pair and extent.
The cursor's existing control checkpoints trim both maps together.
Ordinary leaf statements still go through cs_action_run.

All 18 additional cases matched the pinned reader. The first
three-arm run reported 18/19, test_cs_read_nested_write returning
false on all targets. Replaying both loans showed the first conditional
fits in 2048 scratch words, while the two-arm case returns status 2
there and succeeds at 4096. The test now checks the small refusal
as well as the larger result. The command projection visits nested
arm bodies in addition to the collection table.

## All pinned Contract files

The additional 46 source files produced 34 matching projections, six
capacity refusals and six unfinished components. A larger loan brought
40 into agreement. Tracing the six component stops by line identified
three elif chains, one h2 and two persist suffixes. The new reader
uses a stack for elif arms and lets. Only an elif frame folds into
a singleton otherwise list. A let owns the rest of the current list
and cannot consume the next dedent.

The first two heading drafts failed Lean cutpoints with 3454 and 3455
residual sites. Moving the attribute walk into a separate helper
allowed certification. An attempted unsupported example using let
revealed a false success as an ordinary element. A dedicated header
and body now produce tag 9. The original heading and let probes are
compared with Rust. The unfinished check uses a section instead.

The regular suite now checks all 210 files plus 523 focused inputs.
The projection includes persistence names and sites, heading role
and level values, conditional branch lengths, let names, sites and
body lengths. Each additional length tier has a separate input loan
from the output, scratch and document pools.

### Reading property declarations

The first property comparison accepted foo(old(n)) inside always.
The pending-call log covers only names with a method spelling. The
declaration continuation therefore needs a separate answer about
old(). Walking the expression in operand order also picks the outer
span in old(old(n)). The comparison includes action names, line
sites, predicate tags, raw floating-point bits, membership lists,
frame names, command arguments and expression sites. The probes now
include the eight property tests under semantics/corpus and the
Caltrain test file.

A surviving change to cs_source_inputs returned success after an
input row allocation failed. Testing two discarded props with three
and seven available rows exposed a real difference. The mutant
continued into an unfinished component or a spurious diagnostic.
The published probe expects a storage refusal at both boundaries.

### Themes and color profiles

A theme supplies the tag of the expression to the view parser and
keeps the last expression span for a non-string error. The name
token alone would point at the wrong column for a parenthesized
value. Profiles and constant styles use the same literal line
parser and duplicate descriptor checks. Prior profiles are compared
afterward using their complete dashed names. A discarded theme or
profile has no prior declarations and leaves no state on return.

A separate scan of 933 files outside the contract directory found
a limit in the output probe and an incomplete Rust projection.
Increasing the output to 4096 bytes allowed the launch fixture's
endpoint words to fit. Replaying all five unexpected exits directly
showed a panic in the projection of normalized style expressions.
Adding the ternary tag and its site let the Rust projection finish.
The scan matched 921 files. Twelve reached unfinished syntax, five
of them on a style. Those exploratory results are separate from the
regular source suite.

### Parameterized styles and inheritance

The view owner asks the declaration parser for a type after every
named parameter. Its body can request a whole line of literals or
one expression. Both paths use the same signed number folding,
physical units and extent log. A reduced-motion block holds a
separate list, kept in source order across blocks. The normalizer
then handles inheritance and turns conditional values into ternaries.
The original two combined loops failed the Lean cutpoint check at
3880 residual sites. Moving parameter traversal and motion list
transfer into helpers resolved the check.

The production comparison suite adds all 933 consumer files from
the pinned directories surveyed here. The test enumerates files
before invoking either reader. Every input outside the explicit
unfinished map must match the independent Rust projection. Each
unfinished file must be accepted by Rust and stop at the specified
token and production in K. The check compares all responses again
between native and Wasm, including every byte outside the returned
lengths. The inputs have a 65536-byte ceiling separate from all
other argument and result loans.

### Extending NameSpans and accepting trailing route screens

The declaration collector stores pending extension items after the
29 File fields. Sealing creates type 84 only if an extension exists
and attaches it to NameSpans field 6. Assertions use the parser's
strict equality flag for the left expression only. Inline data uses
its expression span as the path site. Syntax keeps a path literal
unloaded until a separate loader supplies the data.

The first replay matched Caltrain, Fieldbook and the Shop helpers.
The static blog reached line 11, column 25 and reported an expected
newline on HomePage. Rust accepts a screen before or after a route
field. The shared attribute reader now supplies separate positional
and named sequences. Two forward cursors recover the corresponding
token IDs in linear time. The declaration owner rejects a second
screen and noncomponent positionals.

## Original guard predicates, action signatures and previews

The guard query reads the authored prefix using cs_norm_read and calls
the same scoped traversal as inline operation 6. The first object in
the fresh workspace maps authored rows to expression objects. After
the walk, mapping each name back to its first resource declaration
preserves the original lease. This costs a fresh decode per distinct
predicate. The consumer can intern its predicates and reuse each name
list while the generation and revision stay fixed.

The source projection now checks preview names, argument names, value
kinds and sites, provider bindings and body sizes, plus the names,
sites, arity and argument types of action props. A first pass gave an
extra extent to each WithStyle. Omitting that extent before descending
matched the reference. The guard checks require a successful Rust list
before comparing. An initial fixture without an external source shape
and one with an unsupported method produced diagnostics on both sides.
The corrected 23 cases include empty roots, cycles, direct and indirect
reads, lexical shadowing, duplicates and sorted multi-resource results.
Six further Wasm cases check stale handles, a non-expression row, short
input and output loans and scratch exhaustion. The projection matched
1774 inputs, with one additional API file still returning status 4.
All 34 three-arm tests and 1870 byte-for-byte native comparisons
passed. The native source probe certified 10002 of 16125 sites.
The guard adapter passed a standalone Lean check with two of 13 sites
certified and the remaining checks retained.

## Endpoint groups and component chrome

The API continuation stores parameter lists and shapes until all
header tokens have been read. It can therefore lower a verb using a
base URL from a later line, and merge inherited headers without
reordering local lines. Alias pairs and inferred shapes are separate
sorted maps. Chrome records retain the last value for each field.
The first cutpoint check rejected the larger projection in
cs_probe_extensions. Splitting the map comparison into cs_probe_maps
passed without compiler flags. The comparison covers generated lines,
spelling, shape tags, ordered aliases, chrome sites and field expressions.

All 210 Contract and 933 additional pinned files now enter the Rust
comparison. Together with 655 focused inputs they matched 1798 Wasm
projections. This tests selected fields and first diagnostics. It does
not prove arbitrary grammar coverage, complete diagnostic lists or
full AST equality. The four former gaps must still be Rust successes.
The source check passed 36 three-arm comparisons and 1893 native
responses matched Wasm byte for byte. The Wasm probe certified
10278 of 16621 sites and retained its other runtime checks.

## Use-site fills and argument thunks

Each pending slot stores the enclosing fill, lexical environment and
instance. Entering a placeholder switches those three values and
retains the active region. Retained uses rebuild their child list in
the caller. The checked walker reports children under a slotless use
at the first child and keeps the callee body. Invalid placeholders
join the same ordered error stream.

An argument thunk keeps an Expr and parameter site until the walk
releases its immutable text loan. Publication then appends the
generated name ranges, extends the same lease and seals the owner
table. Separating the argument scan from the frame loop eliminated a
Lean cutpoint rejection in cs_v_walk. The new comparison hashes the
ordered component names, parents, caller sites, thunk spellings,
instances, arm ownership, parameter spans and resolved expression
tags and sites. Forty-eight full, typed and selective cases matched
Rust, plus 15 region and 11 ordered error cases.
The 38 three-arm tests passed and 1954 native responses matched
Wasm byte for byte. The native build certified 10311 of 16734 sites.

## Local action graphs in the document lease

The substitution pass edits private clones in preorder. Document
publication needs children first. The adapter reserves a suffix for
the resolver, copies checked and hygienic actions and the ordered
diagnostics as a forest, reverses that forest and translates links
using the schema. The original Component and its children survive.
Owners track the selected copy. An independent Rust traversal compares
both sets of action names, local names, parameters, calls and reads.
Twenty-two root and ordered error projections and 17 paired graphs
matched. A three-arm run failed test_cs_nested_actions on all three
backends. A Wasm replay isolated capacity in the destination rows and
cells. The test now checks the small loan refusal before retrying with
2048 words per pool. Separate calls reject stale views and empty
scratch.
The retry passed 39 three-arm tests. All 1995 native responses
matched Wasm byte for byte. Guard probes now supply an exact row
loan and an out-of-range condition. Both surviving guard mutations
failed on replay.

## State lifting and scope

The caller and slot frames retain their own substitution bounds.
The child first reserves spelling ranges and synthetic identifier rows
for all its states. Its initializers, view and forwarded arguments then
see the full environment. Publication materializes the reserved names
after releasing the read-only text loan, before extending the document
or assigning owners. The owner index is local to field 5.

The twelve-use comparison exhausted the small pools on full and typed
expansion. The native trace retains each short result and the retry
with larger pools. All 72 tables matched Rust across three expansion
modes. The initial local test returned zero on each backend. Increasing
only the raw token loan from 384 to 768 words produced the expected
digest. The test checks the refusal before retrying.
The retry passed all 40 three-arm tests.

## Sections and named placeholders

cs_p_node_section supplies the token requests and combined @name
site. The ordinary node stack folds the child list, with one inline
for child when requested. An empty body without attributes or a
condition becomes a named placeholder. Section envelopes create no
extra source extent. In expansion, a named placeholder concatenates
matching section bodies in order, ignores unrelated fills and uses
the caller's scope. Repeated placeholders can render the same fill
more than once. The existing refusal table coalesces repeated
diagnostics at one authored site.

Fourteen new section programs, including a retired brace block,
raised the source comparison to 1812 projections. Twenty region
walks and fourteen ordered refusals matched Rust. All 41 three-arm
tests passed. A row loan ending exactly at the live prefix now checks
the difference between invalid input and insufficient expansion space.
The native section suite matched all 2044 Wasm responses byte for
byte. The preceding state suite matched all 2021 responses.

## Derive preparation and sharing

Run cs_resolved_derives on private component clones, before substituting
caller expressions. The resulting plan stores an ordinary edge range
of live binding rows and a possible SyntaxError for each declaring
component. Reuse across instances preserves authored declaration
order. A bad plan entry produces its error when used and substitutes
the absent identifier. The caller's props and lifted states form one
fixed scope while substituting the entire resolved list.

The first draft aliased x.span with edit x (LSR1003). Saving the site
before the mutable loan fixed that error. Two shared-derive cases
then refused a generated Let. The scoped walker now keeps the
initializer in the outer scope and checks free names in the supplied
values before entering the body. A first private visit constructor
used the wrong field order (LSR0109). After correction the probes
compared binder spelling, initializer and both binary reads as well
as owner, site and expression shape. All 51 full, typed and selective
tables and five ordered refusals matched Rust. Zero scratch returned
2. Other binder forms still have explicit refusal paths.

The guard mutation replay now includes a malformed expression with
no redirect. Without the immediate return in cs_source_routes, a
later route diagnostic overwrites the expression error. All 95
focused guard combinations matched Rust on the unmodified reader
and 68 differed when the check was removed.
The 42 three-arm tests passed and 2196 native responses matched
Wasm byte for byte.

## Slot declarations and hole sites

Source declarations retain both the presence of a slot on Component
and the ordered names in VNextSyntax. Header slots accept the optional
marker and type spelling. The grouped slot map is ordered by component.
The expression log's hole tag shares a number with the file's view
extents. Translation before committing the expression distinguishes
them. Node and expression holes publish spans in a single traversal
of the surviving log. A disabled member rolls back its holes too.
Fourteen further programs and two region walks matched Rust. All
44 three-arm tests passed.
All 2212 native responses matched Wasm byte for byte.

## Prop defaults and absent values

The source reader stores defaults in the ordered VNextSyntax map,
with both parts of the key sorted. A disabled component contributes
no defaults. At each use an explicit value wins over a default.
A missing input produces an absent identifier at the use site and
contributes its name to a single ordered diagnostic. The same
operand scan handles nested none and empty list typing, skipping
already typed expressions and arrow bodies. The checks cover
1927 source projections, 114 table comparisons, 18 operand paths
and 20 ordered refusals. All 46 three-arm tests passed.
All 2270 native responses matched Wasm byte for byte.

## Injection and provider scope

Provider entries link to their nearest enclosing value. Each frame
and each saved fill keeps its own head. An injected expression uses
the environment of its provider. Slot children consult the head at
their use site. Missing injects contribute one ordered message and
leave absent operands, as missing props do. The tests compare the
provider span through a forwarded argument and check shadowing on
both sides of a slot. The 47 three-arm tests passed. All 2307 native
responses matched Wasm byte for byte, including 28 operand paths,
26 ordered errors and 135 instance and thunk tables.

The checked walker resolves list and let inputs before introducing
their binders. It installs the loop item before the key and closes
the option binding before walking the none arm. The first comparison
missed the #view0 suffix on root locals. Root and nested binders now
use their own serial. The reader also parses disabled view nodes and
restores the original stack, rows and side tables after each subtree.
The 49 tests agreed on all three engines. All 2358 native and Wasm
responses matched, including 1961 Rust source projections, 36 region
walks and 138 instance and thunk tables.

The source adapter now consumes the app grammar's grant triples.
A disabled declaration ignores an earlier app for duplicate checking.
The normalized comparison distinguishes missing root errors from
parse errors. All 27 new fixtures agreed with Rust. The 50 tests
passed on all three engines. All 2385 native responses matched Wasm.

Atom states share the state key and prefix machinery with ordinary
views. A disabled line inside a literal state rolls back the side
maps but retains the value appended by the state child. A slashdash
before a decoration row instead produces syntax-expected-attr. All
36 new Rust checks passed after correcting this distinction. The
52 tests passed on all three engines. All 2421 native responses
matched Wasm.

Members paths store a snapshot of all eight splice counts at the
declaration. Call resolution ignores actions declared inside a
members block when deciding file-wide shadowing. It preserves the
diagnostic on a deferred row, with the original call's block flag.
The reader compares paths, splice counts, member counts and the
deferred names, flags, full messages and sites. The 61 added inputs
matched Rust. All 54 three-arm tests passed and the 2482 native
responses were identical to Wasm.

The checked walker reserves device names once per component before
the first use. These names precede the per-instance state suffix in
the lift arena. Root persistence and tasks remain unchanged. The
first expansion with a members line referenced a later row and the
lease refused the append. Constructing the cleared record before the
root fixed all three modes. Lean rejected the combined table probe
at cs_probe_thunks. Moving the root list checks to cs_probe_root_lists
kept all comparisons. All 56 tests passed on three engines and both
release targets certified. All 2524 native responses matched Wasm,
including 180 instance and thunk tables.

Each multi-arm view uses one region tag. A completed arm stays
below the next arm's body on the work stack. Its pattern names
do not enter the next arm. The 58 three-arm tests passed and
all 2550 native results matched Wasm, including 50 Rust region
comparisons and 192 instance and thunk tables.

The checked table path lifts assignment, let and conditional action
bodies. Hidden parameters precede authored parameters. Writes use the
instance's state name and reads use the hidden name unless the action
declares that parameter. The graph comparison now visits each action
with its own owner and includes both checked and hygienic results.
An initial probe failed LSR1005 on a nested traversal. Extracting a
branch helper fixed compilation. Lean rejected cs_v_actions twice
until the capture and declaration traversals were separate functions.
All 60 tests passed on three engines. All 2584 native results matched
Wasm, including 27 action graphs and 216 instance and thunk tables.

Calls through action props and injects prepend any arguments bound
by the supplying expression. Direct action inputs are excluded from
thunks and value captures in both untyped and typed views. The
60 new comparisons include forwarding through a second use. All
61 tests passed on three engines and 2644 native responses matched
Wasm. The 276 table checks include the final handler call name,
argument order and operand sites.

The component reader copies parameter defaults and attributes from
the declaration parser and part groups from the view parser while
their token positions are still live. The 29 added Rust comparisons
include recovery at the first invalid row, duplicate sections and
disabled declarations. All 63 tests passed on three engines and
2673 native results matched Wasm.

The sequence reader replays only the declaration grammar. A play
reply lists the operand IDs and original token sites, so key and
gate expressions are allocated once. Sequence and task options
share the same type 184 encoder. All 33 new projections matched
Rust including duplicate ended clauses and members positions.
All 64 tests passed on three engines and 2706 native results
matched Wasm.

The component lease now contains tools, requires clauses and
properties. The tool and its generated derives share immutable
clause expressions. A following members line observes those derives.
The comparison covers 49 more inputs and reads every component
derive's name and expression site. Two existing expected hashes
changed with this projection. The Rust oracle recomputed all 31
literal cases. The new expectations passed on all three engines
(66/66) and 2755 native responses matched Wasm.

Each query produces a derive using the ordinary expression rows for
calls and arrows. Clause spans remain on the generated expressions.
The oracle walks each leading chain of calls to check argument
order, arrow parameters, body sites, descending sort and slice
offsets. All 52 added cases matched Rust. All 67 tests passed on
three engines and 2807 native responses matched Wasm.

Lifted state assignment targets remain tied to the instance when
a parameter or a let shadows the read name. A branch saves its
incoming local count and restores it for its other arm and following
statements. The nine new graphs include reads before and after each
binding. Rust's Expr::walk also checks both operands of a computed
value. All 36 checked and hygienic graphs agreed, all 68 tests
passed on three engines and 2816 native responses matched Wasm.

Fragments own a type 92 body and typed or bare parameters. The map
sorts by component and fragment, and checks duplicates after reading
the body. Separating the argument conversion from the request loop
resolved a Lean cutpoint failure. The 38 new source projections
matched Rust. All 69 tests passed on three engines and 2854 native
responses matched Wasm.

The shared type reader now forwards declaration diagnostics to all
callers. Event parameters, directional props, block defaults and
where constraints on props, states and data share the component
and VNextSyntax tables. The richer projection includes prop names,
type tags and sites. The independent Rust reader updated three of
the 33 literal expectations. All 101 new cases matched Rust,
including 24 truncated or malformed types. All 71 tests passed on
three engines and 2955 native results matched Wasm.

All seven scalar refinement targets refer to the original typed
declarations. Leading requires clauses are separated from the
action body without treating a command or assignment of the same
name as a precondition. A previous test for an unsupported return
refinement now verifies the same input's successful Rust projection.
All 74 tests passed on three engines and 3004 native responses
matched Wasm on 2436 source projections and the expansion checks.

The expression walk records the active lexical bindings on entry to
each child. A binder hides the substitution for its own name. Free
names of supplied values force a rename before rewriting the body.
The first comparison of repeated computed inputs found 48 differences
in let placement and spelling. Counting guaranteed and conditional
reads separately keeps the let inside a branch when only that branch
uses the value. The comparison now includes all expression tags,
identifier spellings, sites and pattern or argument bindings across
174 full and typed projections. Two new native cases initially ran
out of source rows and one also needed more destination space. A
Wasm replay with matching short buffers reproduced status 2. Only
the new modes receive the larger loans.

Lifted actions and their view share a prepared derive plan. The
action reads the declaration through hidden prop and inject
parameters. Reusing the view's expression would refer directly to
the use site's argument. The second substitution therefore starts
from the plan's bindings, with the lifted state map and hidden
parameters. The action graph probes include a repeated use, a
derived alias, a branch, a shadowed name and an unused derive.

String enums use the expression parser's vocabulary stream and
field 1 of VNextSyntax. Payload enums continue to use File field 6.
Two map entries with the same name retain the later declaration.
Component section refusals reuse the declaration parser's templates,
including spelling and timer hints. Unknown disabled members skip
one member and an absent name after slashdash is an error. The
section success check now finds each section by its source string.
The previous numeric indices drifted as cases were prepended.

Recovery accumulates syntax error IDs separately from the timeline
token loan. Before resolving calls it publishes those diagnostics
to the ordered buffer. Refused names can suppress a free-call error
without shadowing a method. Member recovery retains its diagnostic
rows through a later refusal in the same component. The Rust probe
uses parse_source_all to check the count, UTF-8 length and an
ordered digest over each code, message and four span fields.

The child action plan runs local substitution before lifting. The
same component can occur twice or be unused. Its errors are emitted
once, before the use errors. Within a call the parameter lets see the
caller, then the callee starts a fresh lexical scope. Hidden values
travel as capture parameters and are rebound ahead of the authored
lets. The checked and hygienic graph probe now includes the lengths
of both call lists, authored and curried counts and binding site.
The nested-call unit's expected digest was regenerated from Rust
after extending the projection.

Calls to action props and injects are marked while lifting. Each
pre-bound argument receives a capture parameter after the ordinary
value parameters. Marker spellings must wait until the target's
lifted name has been allocated. After local root calls, a second
resolution pass visits the marked calls in the surviving graph.
Error order is local, use-site and then supplied action resolution.

The style reader now checks the names stored on completed attribute
rows. A token index from a nested state may already refer to a
different owner when the outer style checks duplicates. The final
prefixed names also distinguish a plain attribute from its state
override. Literal blocks and expression blocks use the same state
grammar. The function reader keeps completed operands on the document
stack. A let consumes two and an if consumes three. The site comes
from the keyword supplied by the grammar. Thirty comparisons against
the Rust result trees check nesting, name order and source sites.

The pagination reader now answers declaration request 7 with the same
ternary row used for single-line expressions. The preceding three
expression requests supplied its operands. Two saved depths and the
last child depth enforce the same 100-operation limit, even when the
deepest operand precedes the final line. The enclosing occurrence
covers all three expressions. The source suite checks 24 normalized
trees using the page result, its arguments and its limit.

File recovery must retain the token stream even when one line fails
to lex. The public all-errors tokenization projection compacts the
error text and clears the token count. The reader now uses mode 2
and merges the lexical rows only after parsing closes. Reuse the
spent raw, side and stack storage for the existing cursor merge.
Parser diagnostics on lexically refused lines disappear before the
combined cap is applied. Template fragment failures are expression
diagnostics and retain their original lexer code and position.
The file tests also compare missing statement names and separators,
empty conditional bodies, view continuations, legacy braces and
invalid view heads with the pinned Rust parser.

Lifted action matches use the same pattern name substitution as
expression matches. A statement arm owns a sequence, so enter its
bindings once, on the first statement. Restore the inherited scope
when the arm ends. The same boundaries apply to the option pair
and its separate none list. The action graph comparison includes the
option name, every pattern binding, locals and calls inside nested
branches. Supplied command detection visits both kinds of arms.

The region and table APIs now share the lift walk. A caller retaining
thunks supplies the explicit table. The regions entry keeps its
original arguments and never advertises a count of inaccessible
thunks. Before the walk, the file action plan resolves declarations
in component order. A retained component uses its original ID to
find the called action list. Original file and component handles
remain live. A prepared list with no further substitutions can
supply the checked result directly. Hygiene works on its own copy.

The single-root action API now shares the substitution kernel with
the two-root API. The action vendor command emits both dependencies.
The single-root form rejects new diagnostics before publishing the
graph. Use the two-root operation for ordered diagnostics. Test the
public path separately from explicit plans and compare both modes.

The old hygiene fixture has a 512-cell output loan. The initial
shared kernel consumed 780 cells including scratch copies of spans.
Use the substitution group's shallow copier for mutable rows and
borrow coordinates from the published prefix. The same fixture now
uses 480 cells at peak. Rebase only IDs from the copied suffix.

Part extraction walks the finished view before publishing a
component. In preorder it records each marked element, its name
and both sites. It removes the part attribute while preserving other
attributes in order. A slot passed to another component changes
ownership for the duration of that subtree. The differential checks
include conditional arms, slashdash, nested slots and nonliteral names.

The assertion request machine keeps a top-level equality out of the
left expression. In a scenario each step owns its own operands. Do
arguments accumulate above the list of completed steps. Expect resets
the optional right operand between steps. Discarding a step restores
the stack, parser and side log. Parenthesized component assertions
use element attribute rules, including shorthand and the first
positional argument's diagnostic span. The projection compares step
kind, names, order, expressions and sites against Rust.

A loop followed by empty and an indented body becomes a When whose
condition tests the length of the list against zero. Keep a bare empty
sibling as its own node. The wrapper and condition retain the source
span of the loop. A template's nested tokens live after the EOF
token. Track the members block by its contiguous interval of side
effects so a deferred method inside interpolation retains its block.

Checked expansion reserves the names of all ordinary child requests
before it resolves derives and before it rewrites arguments, gates
and state initializers. Append the request after its new operands so
the lease retains backward edges. Send targets use the mutation
table. Resource targets distinguish parameters from local bindings.
Every request published through this path is checked against its
owner. The device fixture with a gate now checks the Rust digest
for the instance-specific viewport#1 in place of its earlier
unsupported status. Requests under region gates, route visits,
pagination, continuation wrappers and early-state closure remain
outside the adapter's coverage.

## Motion roles in the syntax graph

[observed] The scope writer had already moved literal_roles and split_top
to K. Its test adapter removes the Rust motion submodule. The Rust probe
in scope/oracle/roles.rs builds expected answers from the pinned source.
The standalone scope mutation run selects an older reachable subset.
After removing visibility, comments and blank lines its reachable
declarations agree with the publication at c92d2e78ca.

The lead now imports the unchanged shared/motion_slots.lsrk published
by motion. The packed keys index the three sets in CsScopeSlots. The
group's own replay and mutation inputs remain unchanged. The production
manifest and generated coverage table use the owner's module. The
optional shared/motion_slot_edits.lsrk supplies typed updates for other
consumers. The owner's consumer test covers all 16384 packed states
and a third time that updates the count on refusal.

[observed] The lex, tree, members, walk and scope graph built on both
release targets with 2746 of 4279 sites certified. The module imports
the five functions used by scope. LSR0202 rejected a first import of
the three unused record names. The three consumer tests passed in all
arms. The graph matched Rust on one million generated role searches and
one million boundary inputs, including 417171 invalid UTF-8 inputs and
186459 quoted refusals. Wasm replayed 193 vectors and seven links.
The scope/motion.rs claim was already complete at rung 3.
