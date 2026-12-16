# Exact3 Markdown in K

Experimental interface for the Exact3 pin in [PORTING.md](../PORTING.md).
See [coverage.csv](coverage.csv) for implementation status. Shipping callers still use Rust.

## Apple provider

[EXPORTS.md](EXPORTS.md) lists the stable MarkdownRange, style and edit
interfaces and the native C ownership contract. Use `./check.sh shared`
for the provider comparison alone. The default check runs it before
the crate replay. The separate [provider evidence](shared/evidence.json)
corresponds to CARGO_TARGET_DIR/markdown-shared/evidence.json. The
standalone K build also emits the two vendorable siblings and C header
under CARGO_TARGET_DIR/markdown-shared.

## Native size contract

Each input slice can hold up to 4,294,967,295 bytes. On native64,
[dispatch](oracle/adapter/forward.rs) starts with the reusable u32
workspace. A full parse reserves at least `4096 + 51*n + 16*L + A`
words for n source bytes, L line feeds and A argument bytes. The
segment operations use 13 in place of 51. A single u32 index cannot
address even the initial reservation for a 90 MB paragraph.

[pg_initial and pg_retry](paged/runtime.lsrk) choose the first allocation
and cap growth at u32::MAX. When a retry would exceed 400 million words
or the capacity refusal cannot supply a u32 minimum, K selects the
[wide K parser](wide/mw.lsrk). This threshold only chooses a storage
layout. K retains the complete parse, including lookahead across lines.
Directory entries, indices, loop bounds, allocation counts and result
offsets are u64. Each K slice still has a u32 count. Eight disjoint
slices cover the common case. The [128-slice version](wide/mx.lsrk)
addresses up to 549,755,813,760 words, allowing all 67 words per byte
of the worst initial source reservation plus room for configuration,
edits and output. Both use the same request tags and result layout.

Supply fresh zero-filled u64 storage to each wide attempt. Full banks
come first, followed by at most one shorter bank and empty slices.
The first bank supplies the stride. Read absolute word i from bank
`i / stride` at offset `i % stride`. A successful result can cross
banks. The [host loan](oracle/adapter/wide.rs) uses a zeroed allocation
so unused columns need no eager writes. Virtual storage can substantially
exceed resident memory. These dense operations still need a 64-bit host
with enough memory for the live columns, generated strings and result.
The Wasm32 arm uses the original ABI within its address space.

[stream.lsrk](stream.lsrk) continues to reuse windows for unconfigured
plain and plain-range requests above 16,384 bytes when a safe cut is
available. The full-document path also handles a window that cannot be
released, including one long line and unmatched opening brackets.

A Rust field can span many K slices. The [field functions](fields.lsrk)
take UTF-8 pieces of up to 1 MiB. A command name is decided by its
first piece because the longest name is ten bytes. K folds the argument
into a tag and an optional heading level. The host attaches the original
string for Link or Figure. For JSON, K emits both quotes and every
escape. The host appends the returned bytes after any existing prefix.
Video keeps five path bytes and a query/fragment flag between pieces.
A reply's first piece already covers the complete K admission limit.

For the other operations with oversized input, md_stage writes the
source, argument and both configuration arrays into the loan. Each call
returns a line-feed count. [mp_request](wide/mp.lsrk) reads these regions
without a contiguous foreign slice. Source starts at word 128. Eight
lookahead words separate it from the argument count, argument bytes,
kind bytes and face bytes. The caller supplies all four byte lengths.
K projects public UTF-16 endpoints to u32. For a non-ASCII table it
also reports a carry so Rust can apply its active overflow policy.
The whole-document plain path uses the end of the document independently
of any explicit u32 range.

### Continuing beyond 128 banks

[pg_plan](paged/runtime.lsrk) chooses the route, word count, staging
offsets, endpoints and mode. When a request outgrows the direct banks,
K switches to a paged workspace. The host supplies a zeroed backing
page of up to 1,048,576 words for each ordinal K requests. Only the
active page and a 414-word continuation cross the ABI. K owns the
first 128 directory words, instruction position, frames, operand stack
and published result interval. pg_begin clears the continuation.
pg_step returns 1 with the required page number in word 131 on a miss.
Resume with the same continuation and page width. A return of 0 means
word 132 holds the parser status. A short continuation or empty page
returns 2. A PC beyond the program returns 3. The host copies the
published byte interval only on success.

[The generator](oracle/pages.py) lowers 189 reachable staged K functions
to [18,666 instructions](paged/program.lsrk). Each workspace read or
write can yield without losing the expression's operands. The generator
checks stack heights at control-flow joins, sizes frames along the call
graph and preserves short-circuit evaluation. Python parses the K subset
during generation. The resulting program runs entirely in K. Common
requests still use the compiled parser directly.

No bank count selects an empty result. Dense analysis still needs host
memory for the live pages and result, and the interpreter costs more per
operation. The largest paired dense document was 256 MB. Actual 4 GiB
wire calls exercise splitting. Tests use reduced widths to force page
misses without allocating a multi-terabyte workspace. The panic for
invalid replacement order matches stock Rust.

## Interface and ownership

A synchronous call borrows UTF-8 bytes and UTF-16 selection endpoints.
K validates text, allocates rows and strings in a resettable word region,
and retires the scratch rows together at return. K alone advances cursors and publishes
the ordered result. The caller supplies raw storage, retains the source,
and owns the published interval until reuse. Discard unpublished storage on
failure and retry from the original input. Page loans resume within one synchronous
request. No reference survives into the next request.

| Rust item | K counterpart and owner |
|---|---|
| Shared request storage | pg_initial, pg_grow, pg_retry and pg_plan choose loans. pg_begin and pg_step own execution across page changes |
| Typed field encoding | pg_number, pg_schema and md_json_part emit decimal fields, configuration structure and escaped bytes |
| BOLD, ITALIC, CODE, STRIKE, LINK, IMAGE, MARKER | MD_ constants with the same names and bit values, immutable |
| Range {start,end}, new, caret, Default | md_range, md_caret, zero pair. Value endpoints belong to the enclosing row |
| ParagraphKind {Body, Heading, Bullet, Ordered, Task, Rule, Fence, Code, Footnote, Table, Embed, Image, Video}, Paragraph | md_blocks owns start, end, content, wire kind, level or checked bit, code language, depth and quote |
| Span, Replacement {Bullet, TaskBox, Rule, Footnote}, Replaced | md_style owns ranges, flags, target, wire replacement tag and ordinal text |
| LinkSyntax, Footnote | md_style owns open and close ranges, ordered labels, ordinals, references and optional definition |
| Styled, style, style_with | md_style builds paragraphs, spans, hidden, replaced, footnotes, links, delimiter pairs and atoms in one region, with optional kinds and faces |
| AtomForm {Scheme, Relative, Prefix}, AtomRole {Button, Link}, AtomKind | md_atoms owns ordered names, match strings, form and role codes |
| AtomFace, Atoms, parse, is_empty, face, spoken | md_atoms reads kind and face JSON. Face lookup by source retains label, icon, title, color, backgroundColor, direction and ariaLabel. Zero kinds disables matching. Spoken mode substitutes accessible labels |
| Atom | md_recognize owns source range, kind index, source, href and default or resolved label |
| Provider {YouTube, X, Instagram, TikTok}, name, Embed, embed, video | md_embed owns provider name, id, original URL, frame and poster. md_video or md_path and md_suffix return an extension predicate |
| Segment {Text, Image, Video, Embed, Table, Fence, Widget}, segments, segments_with_fences | md_segments owns text, caption, target, embed fields, cell rows, language or widget kind, body and closed flag. Split flag selects ordinary fences |
| plain, plain_with, plain_range | md_plain owns the clipped text with substituted labels. md_plain_stream reuses K tables for unconfigured ranges |
| Role {Ink, Code, Link, Marker, Quote}, Piece, AtomPiece, pieces, pieces_with, spoken | md_pieces owns text, scale, weight, italic, mono, strike, href, role, optional source range, indent, hang, optional atom metadata and spoken concatenation |
| ReplyRun, reply_runs | md_reply owns optional inert text, strong and code rows |
| Selection, selection | md_selection owns common formats, mixed bit, link and unavailable commands |
| Command {Bold, Italic, Code, Strike, Link, Heading, Bullet, Ordered, Task, Quote, CodeBlock, Footnote, Figure, Indent, Outdent, ToggleTask, Newline} | md_name and md_argument use md_command to map toolbar names to tags in declaration order. The request owns the argument |
| Edit, edit, apply | md_edit owns sorted replacements, resulting selection and applied text |
| wire module, style, styled, json_string, command, edit, selection, selection_with | md_wire emits exact JSON from those rows, md_json and md_json_part quote data, md_command validates names and arguments |

All public collection fields are ordered values. No Rust collection or parser
crosses the production interface. Rust under oracle is test scaffolding only.

## Reproduction

Run from this directory with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR
and CARGO_TARGET_DIR set by the caller. Set RUST_TREE to the pinned
Exact3 workspace for the differential, integration and timing runs.
The toolchain also includes clang, Cargo, rustc, Python 3, Node and
wasm-ld. For macOS use an ld64.lld that reads the selected SDK stubs.
The third auditor found LLD 21 incompatible with MacOSX27.2. Both
linkers are LLD 22.1.8 on the lane host. The gate runs the full
256 MB stock comparison in one process with the adapter. Allow ample
memory for both implementations (about 37 GB peak RSS in a local
paired run).
Supply a populated Cargo cache including the locked ibex3 git dependency.
No network access is needed.

```sh
./check.sh
```

The gate writes a fresh evidence.json under CARGO_TARGET_DIR/markdown-check.
The [checked-in copy](evidence.json) is a snapshot of a successful run.
Require exit code zero and the final complete flag. Build products, logs,
the integration overlay and generated fixtures live under
CARGO_TARGET_DIR/markdown-check.
The gate reads K_PIN or LASER_PIN and the Exact3 pin from the environment.
It also understands the compiler-pin and exact3-pin files under KPORT.
Otherwise set COMPILER_PIN and EXACT3_PIN to the full commit IDs if the
compiler and reference are outside their Git checkouts. Select Rust 1.100.1
with RUSTUP_TOOLCHAIN. The gate records rustc --version and hashes LASER.

Use `./check.sh build` for standalone K verification and native bindings.
It needs no RUST_TREE and writes a separate build.json. It produces
md.c and md.rs plus the native static libraries and bindings for mw,
mx and pg. Link all four for the public adapter. Regenerate the checked-in
modules after a canonical parser change with
`python3 oracle/widen.py --write` followed by
`python3 oracle/pages.py --write`. The gate compares the generated files
with freshly specialized K and records a digest for each joined program.
The optional
`./check.sh bench` is a single paired video-suffix workload.

[run.py](oracle/run.py) joins the checked-in K modules in dependency order.
Omit oracle/replay when building a production-only unit. The vendored text
helper matches base snapshot 007. Both modes check the vendored file
against the published snapshot using ../base/refresh.py. The direct md_range and
md_caret return the two UTF-16 endpoints packed high then low in u64.
md_empty takes the kind count and returns the predicate as a u32.
The direct md_video takes a byte slice and returns 0 for
false, 1 for true or 2 for invalid UTF-8. For the other operations call

```
md_request(op, a, b, s, arg, kinds, faces, spoken, edit w) -> u32
```

The four input slices hold UTF-8 bytes. Other inputs are u32, except for
w, an exclusive Slice[u32]. **Rebuild bindings for the word-based ABI.**
Pass the number of u32 elements in w, even when the byte length exceeds
32 bits on native64. Pass empty slices for unused fields.
Selections use a and b in UTF-16 units. For whole plain text use 0 and
4294967295. Optional atom configuration uses the same two JSON arrays as
Atoms::parse. Bit 0 of spoken selects accessible labels. Bit 1 transports
already materialized fields. In that mode use scheme for a Scheme payload,
link for Relative, and prefix for Prefix. Caller-edited directions, empty
names and scheme case are preserved.

| op | Input and result |
|---|---|
| 0 | Video predicate as an ASCII digit |
| 1, 2 | Full style in reading or reveal mode, including the extra public fields beyond wire JSON |
| 3, 4 | Plain range or optional embed |
| 5, 6 | Segments, with ordinary fences split for 6. a is a UTF-8 byte limit, zero for unlimited |
| 7 | Pieces followed by the spoken value |
| 8, 9 | Wire selection or edit JSON. For edits arg is a length-prefixed command name followed by its literal argument |
| 10, 11 | Inert reply runs or JSON string. An empty output for 10 means None |
| 12 | Parsed atom configuration |
| 13, 14 | Style JSON in reading or reveal mode |
| 15 | Selection fields without wire wrapping |
| 16 | Reserved for inspecting private selection state in tests |
| 17 | Parse command name s with argument arg, returning tag and heading level |
| 18, 19, 20 | Serialize a Styled, apply an Edit to s, or speak pieces. arg carries the materialized fields |
| 21–37 | Direct edit in the command order above. arg holds the destination or decimal heading level. Edit JSON is followed by the applied text |
| 38 | Return the one-based position of s in the sorted face table, zero if absent |
| 39 | Provider name for a one-based provider tag in a |
| 40, 41, 42 | Decimal projections of range, caret and kind emptiness for the oracle |

Only status 0 publishes a result. Interpret the directory in words.
Read one byte per word in w[w[2]..w[0]]. On 1 discard the result and
retry. If w is nonempty and w[0] exceeds the provided capacity, it gives
a requested minimum in words. Otherwise double the capacity. Status 2
signals invalid UTF-8 and 3 signals an unsupported tag or invalid fields.
Discard all work on an ABI trap. The Edit adapter maps out-of-order
replacements (status 3) to a panic.

The adapter starts with 4,096 to 12,288 words. K can return a text segment or a single
unformatted paragraph using constant scratch. Plain text in the same
subset needs three words plus the returned bytes. General parsing counts
physical lines, reserves columns by operation and checks the size in u64
before writing. The segment functions accept any usize limit. Distances
in one source slice fit u32. The staged entry uses the full usize limit.

A slice can contain at most u32::MAX elements. The host must be able to
lend storage for intermediates and output. See the native size contract
above for the retry and promotion rules. The original region can be reused
after consuming the result. Clear a wide region before using it again.

The non-JSON values use decimal fields terminated by a colon. Strings
carry a byte count followed by exactly those bytes. A semicolon ends a
variable group where needed. Piece scales and indents use f32 bits.
Segment borrows are byte offset and length pairs, with empty slices
normalized to zero. A source offset of 4294967295 introduces a decoded
owned destination string for one input slice. The staged version uses
18446744073709551615 to avoid an actual byte offset. [forward.rs](oracle/adapter/forward.rs) gives
the complete field order for conversion in both directions. Optional source
and definition ranges use a single minus sign for absence. Any pair,
including two zeros, indicates presence.

## Evidence boundaries

The Rust harness regenerates vectors from the pinned source. Both native
arms and Wasm check every original. The Pilot driver distributes requests
across test files with one bounded fixed array per test. Each original
over the conservative 1 MiB test budget gets a smaller request in the same family and an
independent Rust answer. The audit checks the multiset of actual test
literals including duplicates and requires a passing outcome for every
batch. [research.md](research.md) describes what is lost by reducing a
large input. The full Rust test bodies and the llp-terminal reader tests
exercise the adapter separately. The native wide specializations run
the committed corpus with small strides and a test spanning every bank.
The adapter also compares six operations on 1, 16, 80 and 256 MB inputs.
See [ceiling.rs](oracle/ceiling.rs) for the exact shapes and limits.

Rust owns the public values and converts field layouts. K runs each
operation, including provider name selection and face lookup. The adapter
maps a K-returned index to the corresponding borrowed Rust face. No
reference parser is linked into the integration overlay.

[The adapter control](oracle/bypass.py) matches the declarations in the
installed adapter to a list of expressions in declaration order. It runs
each with a fresh trace, first checking the result against stock Rust.
A second process changes the selected K request or its returned value.
A working adapter must observe both the completed call and the change.

Each public function then gets its own scratch build. Its original body
runs and the function substitutes the typed result captured from stock
for the measured fixture. Each build must still match the ordinary
answers, then fail at that function's changed-result assertion. The gate
also injects the stock JSON writer, five early exits and two partial
shortcuts. The partial probes include unmarked text and replies at 2,048
and 2,049 bytes. These controls test specific calls and input classes.
They cannot rule out every possible input-specific shortcut.

The [staging probe](oracle/staged.sh) reduces the slice limit and the
chunk size in a separate copy. It checks source, argument and both
configuration fields across banks. A second copy uses 16-word banks
for a million generated wire styles, each with more than 16 source bytes.
The typed generator compares scale and indent by bits and varies both
fields on input to spoken, including signed zeroes, infinities, a NaN and
the smallest positive subnormal. The carry test runs all four
combinations of overflow checks and debug assertions. The [parity
driver](oracle/parity.py) requires a complete JSON entry and a pass
on all three arms for each expected test.

The committed [fault corpus](oracle/vectors.bin.gz) is regenerated and
compared after decompression. The [sweep verifier](oracle/sweeps.py)
checks [input hashes](oracle/sweeps.json), the compiler and reference
pins, the saved regression results and the exact failing vector for
each of the 52 original seeds against fresh Rust. The [baseline](oracle/baseline-10.json)
records those 52 refusals and all 96 saved edits before the paging change.
This lets the normal gate verify the evidence without rebuilding every
mutant. If an input changes, refresh the affected results under the
matching compiler and review the ledger before publishing new hashes.
The original wide and narrow sweep tables retain their historical pins.

The [paging samples](oracle/page-mutations.tsv) use seed 10. With the
lane environment loaded and TMPDIR in scratch, repeat for each changed
file in paged/ using its own filename. Each command must first pass
on the unmodified copy.

```sh
kmutate paged/runtime.lsrk --root . --seed 10 --max 40 --jobs 2 --timeout 400 \
    --fast 'python3 oracle/page_check.py fast' \
    --run 'python3 oracle/page_check.py full' --out "$TMPDIR/runtime.tsv"
```

The fast stage checks policy boundaries and 512 fixed calls. The full
stage compares all 72,540 staged cases. The 46 video requests have a
separate entry. The initial search rejected 74 edits. The new
test_pg_short_frame rejects one more, leaving five equivalent sites.

[Mutation counts](oracle/mutation-counts.tsv) describe the initial search.
[Second sweep](oracle/mutation-counts-2.tsv) records seed 5 with 24 edits
for entry, base and inline, and up to ten elsewhere.
[Third sweep](oracle/mutation-counts-3.tsv) uses seed 6 and samples
32 changes in stream, 12 in entry and up to six in each other file.
[Fourth sweep](oracle/mutation-counts-4.tsv) covers the two wide
implementations using native K. The reported timeout came from
disabling LF advancement. Wide replay now guards that case explicitly.
The [freeze sweep](oracle/mutation-counts-5.tsv) records the new field
and staged functions and the updated block tests on compiler update 7.
[Regression edits](oracle/mutation-tests.tsv) record the previously accepted
non-equivalent sites and the reviewer's additional faults. Positions are
one-based. The [equivalence ledger](mutation-survivors.tsv) explains
every remaining survivor.

Rust generates the expected Unicode alphanumeric transitions across the
entire scalar range at check time. The standalone K build consumes the
checked-in table without Rust. No platform math functions or NaN-producing
operations are needed for the finite scale and indentation calculations.

## Scaffolding

The oracle and check harness occupy 5,642 lines (5,619 under oracle
excluding adapter and data, plus 23 in check.sh). The adapter occupies
1,154 lines including installation and integration scripts. The two root
K test files add 64 lines. The shared package adds 21 lines for publication
and 100 lines for the optional native C adapter. Counts use newline bytes and exclude the
compressed corpus, JSON evidence and TSV data. None of these contribute to the source
coverage count. See [the audit response](AUDIT-RESPONSE.md) for the
new regressions and remaining resource limits.
