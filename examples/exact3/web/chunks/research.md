# Static web chunk study

## Ratchets

The primary baseline is ratchets256, 50,000 calls over the same 256 logical
spans in preallocated storage. Alternate order for nine pairs and compare
checksums. Report elapsed ns and live input bytes. Both loops allocate
nothing per call. This excludes Rust-to-column conversion and measures
the K binding. The shared machine and differing layouts preclude a parity
claim. Rust uses u128. K divides the bounded scaled total upwards before
comparison to keep the threshold exact for all u64 denominators.

## Headers and integrity

Base snapshot 007 supplies constant-space SHA-256, canonical base64 decoding,
encoding and UTF-8. K maps the two URL digits and removes padding. Keeping
the validator tied to a decoded length of 32 rejects alternate spellings.
K sorts origin keys by bytes and ordinal, then scans the original list
with a duplicate mask. This preserves first-use order without scanning
every earlier row. The same heapsort orders document keys, where the last
row wins. Both paths use linear scratch and O(n log n) key comparisons.
Reference tests drive the recording entry points in oracle/vectors.rs.
All three builds compare bytes and refusals, including a one-byte-short
destination before each successful write. The browser does no work here.

## Packed documents

K holds a temporary lowercase copy per HTML slice and a span arena per
document. Map contents are opaque. The two surrounding slices validate
independently. Publication checks each document in supplied order, then
sorts the output index by filename and replaces prior entries of the same
name. The adapter converts that table to the existing Rust Value type.
No JSON parser or serializer runs in the adapter. Each K call receives
one page. The uncommitted Rust map holds successful results from earlier
pages and is dropped on error. Per-page indexes use three u32 words per
row. The host's script output starts at 128 bytes and grows to the count
K requests on overflow. A sparse 8 MiB document previously reserved
32 MiB for spans. The K lowercasing copy remains proportional to input.

Five early refusal replays ran out of output space writing the first valid
document before they could reach a malformed second one. The replay now
reserves that space and compares the second diagnostic. Native generation
composes tags, quotes, Unicode whitespace, raw text, map ranges, broken UTF-8,
controls, digests and origins. The first million iterations agreed for each
of seven policy paths. Each input is checked at run time, with exact errors.

## Closures

No shared ECMAScript parser and scope graph were available. The local
chunk_js fragment uses a token arena with delimiter links, lexical binding
ranges and byte offsets. The first regular function supplies the session.
The close pass stores reference points once per template, unions writes,
then emits modules in key order. Getter fields compare as rendered text.
The seed from the Rust test invokes three extra analyses with empty bindings.
K checks the resulting six calls separately from the ordinary three.

The fragment covers ASCII identifiers, quoted literals, comments, simple
declarations, parameters, assignments, updates, property and shorthand
references. The STEER pass added nested template interpolation, simple
regular-expression contexts, function-scoped var, compound writes, rest
parameters and destructuring patterns. A slash after an operator exposed
a conflict between the regex scanner and /=. Keeping the assignment token
in that case fixed the lexer position test. The binder now accepts a
destructured arrow parameter that previously returned -12. A new Rust
vector checks that exact input and a malformed pattern still fails.
General ECMAScript syntax checking, complete scope rules, Unicode names,
regex disambiguation and Oxc diagnostics remain incomplete. Some unsupported inputs return -12, others can produce
a different result. It cannot safely replace Oxc for arbitrary modules.
The million generated cases vary names, reads, writes and template bodies in
this fragment. They cannot establish parser equivalence.

## Oxc query boundary

The general module path replaces chunk_closure.rs in the disposable
tree. An Oxc query produces six-word rows over UTF-8 bytes. The kinds
and payloads follow oracle/adapter/oxc.rs. Compilation and standalone
replay require no Oxc or Rust sources. In integration, Oxc still supplies
the parse and scope graph, including decoded identifier spellings and
original reference positions. This holds the source row at partial.

K owns the first-function selection, sorted bindings, write union,
helper intersection, reference ordering, template output and context.
The context sorts rendered getter fields between get and identifiers
whose spelling follows the getter prefix. A binding can be written by a
later template, so the first pass retains insertion points and the second
renders only after all writes are known. Public calls pass one batch to
K. Packing all raw facts up front can parse templates after an earlier
error and costs extra space. The first public error still wins. The
test-only close_with seam obtains the bound set from K before running
the counting callback. It preserves the original one- and two-analysis
tests without delegating closure decisions to that callback.

Oxc errors cross as fields. The K renderer preserves absent versus
empty strings, order and primary flags on labels, byte spans, severity
and optional diagnostic data. oracle/unicode.rs generates the Unicode
escape transitions for Rust string Debug using every valid scalar on
the pinned Rust toolchain. The check compares that output to the K
constant in unicode.lsrk. No Rust formatter runs in the adapter.
The Exact3 diagnostic seam uses a different representation and renderer.
The failing standalone diagnostic reproducer isolates the missing
source-to-facts operation. With Oxc facts the same error replays in K.

## Earlier integration controls

The Cargo wrapper passes generated bindings as a separate library so
the web crate retains its unsafe-code ban. Rustdoc needs the same flags
through RUSTDOCFLAGS. The first run failed to import chunks there, then
the exact compile-fail doctest passed on rerun. Two nested browser
subprocesses emitted extra summaries. Counting unfiltered top-level
summaries gives 1,036 passing web tests, 47 failing and 250 ignored.
The untouched tree failed all 47 selected names on rerun. The routes
dependent reported the same seven failures with and without the adapter.
The full run records each failing name and diagnostic excerpt. The web-bake dependent passed all seven tests. These controls
do not establish a passing integrated crate.

The first library-only run had one additional failure because a symlink
in TMPDIR was observable. Resolving TMPDIR before invocation repaired it.
The optional session-web run reported 6 library passes and 62 failures,
including missing playwright-core, then 1 pass and 2 failures in conformance.
Its CLI tests launch cargo without the required flags and use a temporary
directory outside this workspace. The run was interrupted at those tests.
The first doctest also lacked the external chunks binding. Use the routes
and web-bake dependents for reproduction.

## Cost and tooling

The nine paired measurements in [baseline.csv](oracle/baseline.csv) have
medians of 13,132,965 ns for Rust and 12,848,027 ns for K per 50,000 calls.
All pairs produced checksum 9,050,000. The prepacked Rust input occupies
4,096 bytes and K uses 2,304 input bytes plus 32 error bytes. Neither
loop needs heap allocation. These are storage sizes, not process RSS.
The measurements preceded the larger modules and shared import change.

The initial mixed source join needed consistent indentation. Sibling imports
now let the base files and shared types keep their own indentation. The
Wasm linker expects the generated laser_ prefix. The test arms differ on
nontermination. A lexer fault caused native binaries to spin even though
Pilot has fuel. The per-site campaign now limits process CPU time and
rejects a mutant binary that exceeds the execution budget. A timeout
from kmutate itself is an unexplained finding.

A [repeat with sibling imports](oracle/import-bench.csv) under concurrent
load measured medians of 27,666,620 ns in Rust and 33,361,278 ns in K.
K took about 21% longer on this run. Checksums and input sizes were
unchanged. Both implementations varied substantially between runs.

## Earlier faults

The five implementation files received 226 kmutate seeds in total,
counting each campaign's final sample once. The last API campaign refused
65/66 and policy refused 40/40. Document tests refused 36/40 initially.
Additional malformed row and flag tests caught three more on individual
replay. Lexer tests refused 38/40 including one by CPU limit. Closure
tests refused 33/40 initially. Testing each output capacity, odd helper
tables and malformed error names caught all seven on individual replay.
The [equivalences](mutation-survivors.tsv) include earlier samples. The
campaign sampled only 40 sites in each file except chunk_api. The
separate fast check injects eleven changes together and requires failures
in the affected test families. Eight adapter bypasses are also probed.

## Earlier compiler audit

The integration checkout and the check environment already used update 4.
The silent-findings list had no group hit. A scan of group sources with
types and the three base modules found 223 top-level declarations, no
duplicates and no unresolved web or base calls. Production contains no
float arithmetic, signed 64-bit slices, exported arenas or large stack
arrays. The largest group-local fixed buffer is 44 bytes. The two policy
comparisons and the token spelling comparison now use base_compare with
checked spans. The replay covers equal, unequal and short windows.
All vendor files match the newest published snapshot, 006. Harness
scripts parse as Python 3.9. Only this group lists the four coverage rows.

Rust reads the prefix and suffix of an import map independently. Changing
one shared range check to two bounds checks lets them overlap. The end
check comes after parsing the prefix, so a comment error there wins over
an out-of-bounds suffix. A missing file now reaches K as a tag. An earlier
diagnostic wins over a later missing file. The adapter reproduces the
panic class for an invalid range or a missing key reached by the original.
The native generator compares five panic/error-order probes with Rust
and varies both map cuts and digest validity.

At that point the escaped spelling of n and an unescaped write failed
all three K comparisons. The [Rust control](repro/reference.rs) resolves
both to the same binding. See the new results below.

The [earlier timing repeat](oracle/steer-bench.csv) measured medians of
52,201,065 ns in Rust and 47,991,414 ns in K with all checksums equal to
9,050,000. Concurrent load makes a performance conclusion premature.

An earlier aggregate runner stopped mutation collection at an equivalent
ratchet edit. The tool returns 1 for any survivor. The harness now deletes
stale per-file output, checks tool status against fresh rows, and rejects
every unexplained survivor. Each site uses the affected replay family
in a checked native build with Lean and forced runtime checks. The clean
and combined fault checks also exercise the three laser test arms.

## Independent audit follow-up

[The response](AUDIT-RESPONSE.md) records the counterexample to the old
probe and the runtime checks added for all eight adapter entries. Recording
a successful call at the ABI return distinguishes correct forwarding from
a Rust answer with the same bytes. Changing the result word also checks
that the adapter consumes it. The generated totals now require both a
matching result and a completed call for each case. The extra instrumentation
is absent from the Cargo integration build.

The new closure cases cover both ECMAScript Unicode escape spellings for
ASCII names. Each source row has a parallel byte store for canonical
spellings. Token starts retain their original positions. References and
shadowing compare canonical bytes. Rendering copies the raw template and
inserts prefixes at source offsets. This needs one extra byte per input
byte plus the existing token arena. A destructuring error initially
included only the first raw byte of an escaped spelling. Returning the
whole raw span lets K decode the name when writing the diagnostic.

The first seven new differences are fixed. The original escaped-binding
reproducer passes. The new [diagnostic reproducer](repro/diagnostic.lsrk)
still fails for an unclosed function. Oxc returns a formatted diagnostic
including primary and secondary source labels. K returns -12 and has no
diagnostic text for it. The module loader and direct consumers of Oxc
span 77 of 183 source lines, at lines 8–18, 22–41, 48–78 and 169–183.
The remaining functions depend on that analysis. The whole source stays
partial, and the integration run leaves the whole Rust module in place.

The update 5 build including sibling modules approved 685 sites and retained
394 runtime checks. The earlier totals were 633 and 376. The change includes
the sort, retry and escape code as well as a different checker. Indexing
the heaps, cursor updates and slice boundaries still rely on runtime checks.
No safety check was turned off. The release Wasm module is 101,305 bytes.

The combined release build with embed approved 1,153 sites and retained
753 on each target. [The seven-group build](oracle/joined.json) approved
6,098 and retained 3,119 on each target. Both exported the 13 public K
functions and passed 189 embed calls in Wasm. Assembly of all 41 groups
with top-level K files still stops on NumWidth in the edits and modes
vendor units. See [the note to the lead](NOTES.md).

## Clean archive check

The clean run used a fresh Cargo target and committed source exported at
83f216529. All 340 Rust rows regenerated exactly. The 362 tests passed on
optimized native, checked native with sanitizers, Pilot and wasm32. Running
replay separately without RUST_TREE passed too. The eleven combined changes
failed 120 comparisons. Per-site sampling rejected 223 of 226 changes with
no timeout. The three equivalent edits affect the ratio's rounding offset,
one redundant search at the end of the document and a keyword prefilter.
All 40 closure mutations failed, including the row-shape guard sampled
before the new fixture in the first full run.

Earlier timing pairs at b5857d448f give ratchets256 medians of
13,714,538 ns for Rust and 14,169,261 ns for K with matching checksums.
These calls use prepacked columns. The scale timings at that commit include packing and output reconstruction. At
80,000 distinct origins plus 8,000 repeats, Rust took 30,197 µs and the
adapter took 271,544 µs. At 20,000 documents the values were 109,213 µs
and 179,841 µs. The 4,097 MiB import-map check cost 8,867 µs and 815,426
µs respectively. This last case spends most of its time moving bytes
that the reference can skip. Each scale case ran once on a shared host.

## Previous integration follow-up

The previous full gate at b5857d448f exited 1. Its replay had 358
tests before the four new mutation regression tests landed. The clean
run above supersedes its mutation result. No production code, generated
binding logic or adapter changed between the two runs.

Across 88 unfiltered web summaries, 1,036 passed, 48 failed and 250 were
ignored. All seven chunk cases passed. The bake dependent passed seven.
Routes passed 84, failed seven and ignored 21. The earlier unmodified
controls from this lane contained the same seven failing routes and 47
of the 48 failing web names. The logs include missing pinned esbuild,
TypeScript and Playwright tools, recorded-output and byte-budget mismatches
and retired fixtures. No tools were installed or records updated.

The additional failure in web/tests/shadow.rs at line 300 expected a
token edit to require a rebuild. Unmodified Cargo passed all 19 shadow
tests on rerun. The first attempt to repeat the adapter suite from the
cached binary lacked the disposable manifest directory and failed two
unrelated path lookups. Restoring the original disposable tree and
running in the package directory fixed both lookups. With two test
threads, the Rust and adapted binaries each passed 30 isolated checks
of the failing case and five complete suites, 95 tests each. See
[the comparison](oracle/shadow-reruns.json). The original difference
remains unexplained. No passing rerun changes its full-suite status.


## Earlier published diagnostic seam on compiler 3214567e

The gate at 2995d1ca73 passed 404 tests from 379 Rust
vectors and the supporting checks on each of Pilot, optimized native,
sanitized native and Wasm. The generated differential ran one million
cases for the ratchet, one million for each of seven policy entries,
one million for each of three standalone fragment entries and one
million for each of the three public calls through Oxc. The last three
include classes, generators, shadowing, destructuring, Unicode names
and invalid modules. The comparison observes a completed binding call.
Twelve probes, including a separate parse-error case, each refused a
skipped call, a forwarded Rust result, a corrupted K result and a
call that discards K output before returning Rust's answer. The last
control masks the injected change. The gate requires every genuine
adapter entry to expose it.

The new formatter and semantic consumer refused 79 of 80 individual
mutations. An initial missing Advice test was added and the sweep
repeated. The remaining zero-length comparison has a proof in
mutation-survivors.tsv. Five unchanged replay inputs matched their
pre-edit digests and retain the earlier compiler pin and results
(223 of 226 refused). Each digest covers replay.lsrk and the staged
imports in name order with zero separators after each filename and
file body. The stored SHA-256 binds this digest to the sweep compiler
pin. The old replay_on check allowed reuse across compiler changes. The
combined 14-seed run failed 137 comparisons, including
the parser prefix, helper selection and live-write changes.

The pre-edit standalone build on the new compiler had 687 Lean
approvals and 392 residual checks. The expanded build has 852 and 496.
The previous joined builds each exposed 14 chunk functions
and pass all 189 embed Wasm calls. All 42 group sources assembled.
The build measurements cover the pair and the seven selected groups.

The previous nine timing pairs had median elapsed
times of 20,315,267 ns for Rust and 16,784,056 ns for K. Each checksum
was 9,050,000. Prepacked input occupies 4,096 bytes in Rust and 2,304
bytes plus 32 error bytes for K. These are shared-host observations.
At 80,000 origins plus repeats the integrated times were 17,239 and
93,590 µs. At 20,000 documents they were 37,376 and 61,264 µs. The
4,097 MiB import-map run took 2,554 and 193,870 µs.


## Integrated Oxc batch

[The unfiltered run at 2995d1ca73](oracle/full-evidence.json) exited 1.
All seven chunk cases passed. The full web crate passed 1,037, failed
47 and ignored 250. Bake passed seven. Routes passed 84, failed seven
and ignored 21. [The before and after counts](oracle/integration-delta.json)
match, including all 54 failure names and captured messages. Each
digest uses the sorted refusal pairs serialized as compact UTF-8 JSON.
The pre-edit tree used the original Rust closure with the previous K
policy and ratchet adapters. This comparison isolates the closure
change. The previously intermittent shadow failure did not recur.

The later adapter change limits the final buffer growth step to the
largest u32 length. The extra probe runs at half that limit, one above
half, one below the limit and the limit itself. A first diagnostic build
placed the helper in the ratchet body of the generated probe and failed
with E0425. The corrected probe declares it at module scope, as in the
integrated adapter. No production K or replay vector changed.

[The focused rerun](oracle/adapter-rerun.json) after capping growth
passed all seven chunk tests and all seven bake tests. It used the
optimized binding and an adapted disposable tree. Only this rerun
filtered the web suite. The unfiltered evidence above predates the
buffer adjustment. Running a separate Cargo suite while the differential
linked the Rust oracle invalidated an artifact in the common target
directory (E0463). Run the gate and separate Cargo suites in sequence.

## Large fields on compiler 3214567e

The repeated 4,097 MiB map benchmark tested an aggregate. A single
large row still failed before reaching K. The second audit now has
separate [single-row](oracle/wide.rs) and [full-output](oracle/large.rs)
comparisons. The old errors and reduced-ceiling reproduction are in
[AUDIT-RESPONSE.md](AUDIT-RESPONSE.md). The full comparison matched all
4,294,967,477 bytes, including deduplication and the following origin.

One-shot calls remain useful up to the 16 MiB packing budget. Above it,
the HTML pass validates each map region in full before scanning. This
keeps the first UTF-8 error ahead of tag errors within that region.
The map's second offset is checked only after the prefix and map event.
A short trailing scalar is retried in the next window. Scanning retains
24 bytes of lookahead for a literal and its delimiter. A short comment
first trapped in a prefix comparison and two quoted attributes exposed
an incorrect tag boundary inside quotes. Fixed replays cover all three.

The window path needs 112 bytes of HTML state, 32 bytes of hash state
and 48 bytes of header state, plus the buffers and retained results.
K uses the unchanged SHA-256 compression function from snapshot 007.
For connect origins, K probes a zeroed slot array with two entries per
origin plus one. It verifies hash collisions by exact window comparison.
When the table would exceed an ABI slice K falls back to checking prior
rows one by one. This has quadratic worst-case time. Allocation of the
Rust return values and retained script hashes still depends on host RAM.

[The new timing pairs](oracle/audit-bench.csv) have medians of 18,309,047 ns
for Rust and 23,506,509 ns for K. Each checksum was 9,050,000 over
50,000 calls. The live input sizes remain 4,096 and 2,304 bytes with
32 additional error bytes for K. This shared-host sample measures the
ratchet, independent of the windowed policy path.

## Standalone unclosed blocks

The previous minimal case, `function f(){`, returned -12 without any
labels. The new web_chunks_block_error reads the delimiter links left by
the standalone lexer. After an opening brace, terminated statement or
nested closed block it checks for trailing whitespace and uses the
nearest unmatched opening brace. The primary byte range is empty at
EOF. The secondary range covers the opening byte. The shared K formatter
then renders the diagnostic. This path needs the source only. The
original reproduction now compares all 420 bytes with Rust.

The new negative case is `const a='`. K still has no complete parser,
so the standalone path cannot report the Oxc unterminated-string error.
`./check.sh unsupported` fails on this difference. The general adapter
still uses the parser and semantic queries from Oxc. The closure file
remains partial. A host allocation or callback change cannot supply
the missing grammar and scope information.

The additional mutation tests exercise a bad UTF-8 scalar, two bytes of
escape space versus one and a single opening brace. The sentinel always
exists on lexer status -12. Dropping the minimum token count check
therefore returns the same status from the brace check. The new proof
is in mutation-survivors.tsv. Both changed replay families were swept
on 3214567e. The six other families matched both digests. The total is
315 refusals of 320 sites with five equivalent mutations.

[The clean gate](evidence.json) at 31de12e8fe reproduced the committed
Rust vectors and passed 469 tests per target. The measured total of
22 million comparisons includes a million standalone diagnostic
comparisons against Oxc. The latter vary the opening and EOF byte
positions, nested delimiters, comments, whitespace and multibyte string
contents. Each call checks that the K export completed before comparing
the returned length and all bytes. This sample covers unterminated blocks
in the fragment. It does not establish a general JavaScript parser.

The standalone build recorded 1,103 approved and 614 residual checks.
[The pair and seven-group builds](oracle/joined.json) reported 1,572 and
973, and 6,931 and 3,649 respectively on both native and Wasm. Each
exposed 19 chunk exports and ran all 189 embed calls. The all-group
assembly failed on ten declaration conflicts outside this group.
The [focused integration results](oracle/adapter-rerun.json) are for
the windowed adapter at 806f259a14. The new standalone diagnostic
does not participate in those Rust calls.
