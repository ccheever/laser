# Edits research

## Span query

The Rust oracle extracts the first nested-record fixture in
tests/it/migrate.rs. It also queries empty, ASCII, CRLF and multibyte
sources with zeros, reversed columns, the maximum u32 and seeded
coordinates. The packed caller result uses two u32 cells and a separate
presence status. This permits the last possible byte offset without
reserving a sentinel in the result. The K query validates the incoming
UTF-8 each time. Rust already holds a validated str. That extra scan and
the FFI call are included in the benchmark.

Use the same 112 inputs 500 times per arm of each pair, including one
warmup pair. Compare rolling checksums. Peak RSS covers both arms in
one process. Neither the sample size nor this shared machine supports
a replacement decision. The base text routines are from snapshot 007.

The first paired run in oracle/bench.txt gave medians of 342,500 ns
for Rust and 6,935,875 ns for K after warmup. Peak RSS was 1,703,936
bytes. K lost on this workload. No allocation occurs inside the K
query. Both the line and column calculation retain checked arithmetic.
Two sampled mutations preserve the result for valid text. The revised
countdown also makes a missing line-zero refusal observable.

## Formatter

The standalone formatter, parser, app root and source loader are provider
operations. K consumes their results, chooses standalone or scoped mode,
checks for uses or member lines, and requests the noncanonical callback
after each successful load. The Rust harness queries format_source_at on
the imported style fixture from styles_rows.rs and failure variants. It
records final bytes, error IDs and callback counts. K replay tests the
decisions at the provider boundary. Integrated Cargo tests cover the actual
formatter output. The syntax formatter still runs in Rust.

## Migration command

Rust's command binary runs from scratch with EXACT_ROOT set to the pin.
K compares both snapshots before issuing a write, advances a checked
sequence, and formats output from display completions. The adapter keeps
the argv and provider responses live through retries. Ops 23 through 26
mean read, migrate, write and display error. The oracle uses the
retired-spelling fixture and records actual file bytes and both streams.
Forcing a failed write and substituting stale completions use protocol
tests. The first sweep missed the expired sequence and malformed text
arms. New boundary tests reject these changes.

## Slate and record copies

The unmodified syntax shared declarations and lex/grammar_table, text
and lex_raw are joined in scratch with a one-token accessor. The editor
streams suffix tokens, tracks delimiter depth, and retains trivia between
field separators. List-index number grouping cannot change a constructor
delimiter or field name. The oracle uses fixes_for_error and checks the
title, range and replacement even when the resulting source would fail
later checking. The first absent-line mutation also returned no edit on a
constructor beginning with its name. Starting the negative input with
an opening parenthesis made the erroneous zero-offset retry observable.
The K writer can request more backing before publishing metadata.

## Batches and revisions

The Rust harness materializes complete reports and observes the resulting
files, replacement counts, severity counts and revisions. K validates
ranges, sorts a permutation, deduplicates adjacent equal edits, skips
overlaps and writes the accepted prefix. The fixed-size hash scratch
and base 007 SHA-256 and hex routines replace sha2. Stable insertion
sort can be quadratic for descending batches, unlike Rust's adaptive
sort. No speed claim is made. The adapter still flattens the reports and
the separate machine module now owns grouping and revision checks.

## CSS values

The private Rust resolver is included from the pin for direct comparison.
Its declaration values, changes, unresolved read order, boundary token
classes, exact errors and remaining substitution credit are compared.
The tokenizer oracle queries cssparser 0.37 for the complete 23 by 23
separator matrix after merging categories with identical transitions.
K scans CSS with a bounded delimiter stack, checks discarded fallbacks,
compares escaped identifiers by decoded scalar, and maintains a sorted
set of reads and the scoped substitution budget. The caller retains
table bytes and offsets across each attempt. Native and Wasm repeat
the same tests. Scope construction still lives in the parent editor.
The adapter translates the ordered reads back to Rust's BTreeSet.
The sampling set cannot establish full cssparser lexical equivalence.
In particular the standalone tokenizer is deliberately limited to
the distinctions needed by migration, including whitespace runs. The reader never exposes standalone CSS tokens to clients.

## Style migration protocol

Migration now scans identifiers with the K syntax scanner, asks the lower
tag vocabulary which attributes read styles, classifies session errors and
orders loading, strings retry and rechecking. The K range writer preserves
trailing comments and handles whole declaration lines. An early harness
inferred the removal range from output. Identical spaces on both sides
made four cases ambiguous. The oracle now executes the original private
remove function, captures its exact range and verifies the result against
migrate_source before emitting a vector. The style join follows the lower
group's inline foundation to preserve no_alloc proofs. Internal duplicate
grammar helpers are private in the staged join.

## Order, rewrites and machine fixes

The declaration graph compares byte strings and deduplicates by last
declaration, then drains zero-indegree names in the order produced by
the reference's sorted map and stack. The oracle observes the private
define routine at each removal from pending. It includes duplicate
names, missing declarations, self-loops and cycles with a ready prefix.
The K implementation trades repeated scans for bounded workspace.
The order audit exposed missing individual capacity tests. Each of the
five output or scratch loans now has an independent short case.

The call fixer tracks string escapes and nesting while finding the
receiver, arguments, comment or body suffix. The attribute table and
method list come from the lower and syntax ports. Calls and renames
publish a packed replacement and title after all bytes fit. The file
planner groups in lexical order, keeps the first revision, filters by
applicability and retains report order inside each file. K checks the
revision and drives the bounded recheck loop. The bridge performs the
read and write calls. An error does not undo earlier successful writes.

The generated comparison checks each CSS token kind and successful
extent, plus whole resolver outputs, errors and credit. The first
attempts found a closing delimiter at top level, whitespace runs,
a hex escape followed by CR and a hyphen before a backslash-newline.
The revised scanner and the additional vectors cover these inputs.
The generator also compares spans, hashes, raw migration scans, Slate
record copies and diagnostic fixes directly through the native ABI.
Invalid single-byte UTF-8 inputs have separate refusal checks.

## Source locations, suggestions and JSON

The scanner emits a five-word record for each token. K compares kind
and spelling and uses an ordinal only for repeated custom declarations
with equal counts. Ambiguous matches retain the converted coordinates
in the message and point at the start of the file. The harness calls
the original Rust helper, including for zero-width and maximum-column
spans. An initial mutation of the token-kind check survived until a
byte order mark at different offsets distinguished the two token kinds.

The suggestions stay separate from automatic edits. K owns the position
and indentation of missing match arms, capability and heading insertion,
clamp expressions, out/derive and the single-candidate projection of
contract_types::HoleInfo::from_message. The structured candidate takes
precedence. The typed-hole projection is local because the type provider
has no corresponding K call in the integrated tree. The first suggestion
audit timed out at 180 s when it advanced past a final whitespace scalar.
The scanner now guards both the end of the expression and the source.
An intermediate compile of the widened match-arm cursor rejected an
assignment to immutable p. Each cursor now advances as u64.

K emits compact JSON in the pinned field order using base_quote and
base_digits. Test both exact-fit and short outputs, malformed offsets,
large replacement coordinates and controls. A bridge allocates the
Rust serde_json::Value from those bytes for the surrounding API. The
error object's own JSON is still produced by Rust. The first wire
audit missed a changed unsigned width and early-error handling. An
additional maximum-usize edit and short malformed file cover those
paths. The oracle rejects an unregistered change to the Rust output.

## Integration and measurement limits

The scratch installer copies the pin, creates a local index for
git-aware fixtures and changes only the six source files. The adapter
keeps Rust test files byte-identical. The test profile at opt-level zero
aborted in the stock integration binary with a stack overflow. The two
sides of the comparison use opt-level 1 and no debug information. The
command uses the pinned toolchain offline with two test threads.
A timing assertion in growth.rs failed on stock at 4.8x and in a later
adapted run at 4.7x. The comparison flags a new failure even if it was
seen on a previous stock run. There is no timing exception list.

A successful local protocol comparison cannot establish the whole
driver contract. In particular a direct call to syntax migration in
tests/it/migrate.rs bypasses the CLI. Diagnostic wording and recovery
cases require compiler behavior outside this group. The button sweep
also fails against the unmodified fixture at terminal.contract lines
236 and 238. These limitations prevent a rung 3 claim. The installed
hashes and per-entry negative builds catch accidental source bypass.
They do not prove end-to-end dynamic coverage of the driver.

The fifteen verification commands approved 737 of 1,230 sites. The
other 493 retain checks. The archive and Wasm counts in evidence include
imported routines repeatedly and should be interpreted per build.
The 1,293 registered lines and 1,249 replay tests differ because tests
can combine cases, and include extra refusal and scratch checks. The
native generated comparison is supplementary. It does not demonstrate
all parser entries on all possible inputs or split loans above 4 GiB.

An installer revision removed extract_backticked_after along with the
old suggestion helpers. The compiler reported E0425 at seven calls
from sibling_use_fix. The corrected installer preserves that helper
for Rust's sibling discovery only. The K capability parser takes its
own message and computes its own range.
The next build reached the missing_docs lint. Both public to_json_value
methods now carry documentation in the installed Rust tree. The entry
probe is a source-integrity test and does not replace Cargo compilation.

## Pre-steer integration run

The earlier comparison found exactly the same 118 failed Contract test
names in both configurations. Both passed 2,273 and ignored two.
Both Cargo processes exited 101. The exact-agent-mcp suites both passed
19 of 19. The assigned slice passed 30 of 31 on each side. The only
assigned failure was the two styled buttons in the corpus. Neither
configuration failed the growth assertion in this last run.

All 1,249 K tests passed on native optimized, sanitizer, Pilot and Wasm.
Each of the 15 modules has a 40-mutant sample with compiler and input
hashes. The audit rejected 587 changes and the survivor ledger explains
the 13 equivalent changes. There were no final timeouts. The final run
reused these samples after matching the compiler, source, tests and
oracle inputs. All 24 negative adapter integrity probes were refused.
The generated comparison covered 1,000,000 nonempty CSS tokens and
1,093,275 cases per operation listed in evidence, plus 546,587 invalid
byte probes. This leaves the AST editor and driver integration partial.

## Update 7 report assembly

The pre-edit run on 3214567e had 737 approved and 493 residual standalone
sites. It replayed 1,249 functions per mode, reused 600 mutations and
reproduced 118 failures in each Contract run. The new tests require an
explicit complete JSON result per file and the exact ordered test names.
Every new mutation pass runs the file's fixed vectors in Pilot first.
The prior 15 samples retain their original command, pin and input hash.

The report uses shared/diagnostics.lsrk plus the shared error and check
diagnostic records. cli_report owns a sorted arena of displayed file
names, the first source for each name, pending use links, stable warning
buckets and exact or unique fallback hole selection. The four-word span
and the ordered error and warning lists are input loans. The six error
handles are checked against the Rust projection on every replay.
The adapter only collects the BTreeMap required by the return type
after K picks its unique entries. The static applicability strings now
use a fallible byte-to-static-string conversion without a Rust cache.

The vendored lower warning rank and syntax cursor retired predicate
are joined from their unchanged source files. The sibling query uses the
first successful prefix in Rust's priority order. Unrelated imports do
not veto a candidate. Reverse imports do. An alias does not suppress
the unaliased symbol. Rust still produces the sibling AST, file and
policy leases, use candidates, applied use text and retired edits. The
report comparison extracts the original private selection blocks. The
sibling comparison uses those private blocks over projected declarations.
The compiler itself remains a separate provider.

The first report audit accepted ten faults. The first sibling audit
accepted five. Short buffers, invalid UTF-8, exact limits and an unrelated
reverse import exposed nine of these. The remaining six have individual
equivalence notes. Source integrity probes both restore the original body
and put the K implementation in a dead branch before the original body.
These probes compare source bytes and do not prove runtime reachability.

The edits.rs full check verified 17 modules with 855 approved and 592
residual sites. The 1,383 vectors produced 1,343 passing tests per mode.
Each of report assembly, use diffs and sibling selection matched one
million generated inputs. All 27 dual source controls rejected both
mutants. Of 680 seeded faults, 661 were refused and 19 were equivalent.
Stock returned 2,272 passes and 119 failures. The timing case
composed_stateful_uses_scale_linearly_curve_b2 passed only in the
adapted run, which returned 2,273 passes and 118 failures. Each ignored
two cases. Both passed 19 dependent cases and 30 of 31 assigned cases.

## Update 7 style traversal

The editor consumes an immutable prefix projection of contract_syntax
nodes, spans, attributes and expression payloads. Subtree ends let K
skip an irrelevant expression and restore the enclosing scope before
the next sibling. The AST loan has no lookup table or computed values.
Each declaration owns a row in a K arena. Pending reads are decoded into
a byte table, ordered using the existing order module and computed
against the current scope. The K editor tracks the remaining 16 MiB
substitution credit across all branches. The splice arena keeps stable
source order. A short destination discards the attempt. No partial
text is passed to the validation parser.

The live Rust installation no longer includes the private CSS module,
Editor implementation, order builder or quote helper. css_adapter.rs
in oracle/ only projects inputs and outputs for the independent CSS
differential. cli_editor_checked uses the error ID, source and span to
plan and publish copies in the same call. It retains a two-word state
over string-table requests. The loader and checker receive the live
policy context through provider calls.

The editor comparator extracts the original Rust visitor unchanged,
lends it the same parsed file and compares the output before reparse.
Four successful migration inputs and nine refusal inputs come from
tests/it/migrate.rs. The remaining inputs include sibling scopes, mixed
template parts, missing and overlapping extents, reused styles and raw
IEEE 754 binary64 payloads. The number operation returns text, compared
byte for byte. Fixed cases include both zeros, both infinities, NaN,
positive and negative subnormals and the largest finite positive value.
Generated inputs also substitute values directly into the parsed tree,
so the numeric domain is independent of parser spelling.

The first editor mutation sample left eleven changes. Added malformed
indices and coordinates, exact table and dependency capacities, short
meta, temporary and order loans and two adjacent scoped siblings. One
test generator initially passed the full order loan despite requesting
a zero capacity. The corrected call exposes the actual limited slice.
The final sample rejected 37 of 40. The remaining three are described
in mutation-survivors.tsv. No sweep is credited for a different compiler
or for a different replay program.

The native ABI lengths and the active byte table use u32. A large raw
literal, its computed value and the other active values can require more
than one window even if no one literal exhausts the address space.
A public record with a borrowed slice as a field fails on this compiler.
A multi-call alternative would need stable range handles for literals,
read keys, computed values and splices between calls. The current visitor
operates within a single invocation. This leaves the file partial for R12.

The first full editor run stopped during the adapted build. Replacing
the old module dropped the outer documentation on migrate_source.
The compiler returned "error: missing documentation for a function"
at migrate_styles.rs:2 under deny(missing_docs). Restored the public
function's documentation in the bridge and regenerated the installed
source hashes. No lint or runtime comparison was disabled.

## Final comparison on 3214567e

The corrected full run verified 18 modules with 1,037 approved and
821 residual standalone sites. All 1,391 tests from 1,430 vector lines
passed on native optimized, ASan/UBSan, Pilot and Wasm. The new
Rust drivers compared one million each for report assembly, use ranges,
sibling selection, editor values, numeric formatting and typed copies.
The original generated comparisons also passed. Of 720 seeded faults,
698 were refused and 22 have equivalence notes. No timeouts.

The installed adapter has 22 replaced entries after removal of the Rust
node and expression visitors, declaration builder, removal helper and
CSS resolver. All 44 restoration and discard controls failed as expected.
Stock and adapted Contract had the same 118 failures by name, 2,273
passes and two ignored cases. Each passed all 19 exact-agent-mcp cases
and 30 of 31 assigned cases, including all 13 migration cases. The
button sweep still rejects two declarations in terminal.contract.
The comparison passed. Both Cargo suites returned 101, leaving rung 3
open. The retained re-export and Rust binding for record_copy_replacement
are now unused because the K session calls the K function directly.
