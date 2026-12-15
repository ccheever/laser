# Exact3 Markdown in K

Experimental interface for the Exact3 pin in [PORTING.md](../PORTING.md).
See [coverage.csv](coverage.csv) for implementation status. Shipping callers still use Rust.

## Size limits and partial coverage

**markdown/src/lib.rs is partial at rung 3.** K handles dispatch but
the Rust host lends a single contiguous region and chooses the retry
size. Each K slice has a u32 element count. The workspace can hold at
most 4,294,967,295 words, including all intermediate and result bytes.
The host can run out of memory earlier. An input field of 4 GiB or
more cannot be passed. Exhausting these limits can panic in the adapter
where the stock Rust implementation answers.

For a dense parse of n UTF-8 bytes with L line feeds and A argument
bytes, K requests at least `4096 + 51*n + 16*L + A` words. This admits
at most 84,214,964 bytes with no line feeds or 64,103,928 bytes of line
feeds, before configuration and output. Dense segments use 13 in place
of 51. These are bounds on the initial loan. Output expansion and
configuration can reduce the usable size.

[stream.lsrk](stream.lsrk) handles unconfigured plain and plain-range
requests above 16,384 bytes that need parsing. It keeps complete blocks
or resolved parts of a multiline paragraph, reuses the parser columns
and accumulates just the requested output. The dense bound applies to
one window. A long unresolved block can still force a document-sized
window, for example an unclosed fenced block. Configured plain, style,
pieces, editing and selection still use document-wide tables. The
successful large plain comparisons do not cover those cases.

## Interface and ownership

A synchronous call borrows UTF-8 bytes and UTF-16 selection endpoints.
K validates text, allocates rows and strings in a resettable word region,
and retires the scratch rows together at return. K alone advances cursors and publishes
the ordered result. The caller supplies raw storage, retains the source,
and owns the published interval until reuse. Discard unpublished storage on
failure and retry from the original input. There are no callbacks, suspended
jobs or references into an earlier request.

| Rust item | K counterpart and owner |
|---|---|
| BOLD, ITALIC, CODE, STRIKE, LINK, IMAGE, MARKER | MD_ constants with the same names and bit values, immutable |
| Range {start,end}, new, caret, Default | md_range, md_caret, zero pair. Value endpoints belong to the enclosing row |
| ParagraphKind {Body, Heading, Bullet, Ordered, Task, Rule, Fence, Code, Footnote, Table, Embed, Image, Video}, Paragraph | md_blocks owns start, end, content, wire kind, level or checked bit, code language, depth and quote |
| Span, Replacement {Bullet, TaskBox, Rule, Footnote}, Replaced | md_style owns ranges, flags, target, wire replacement tag and ordinal text |
| LinkSyntax, Footnote | md_style owns open and close ranges, ordered labels, ordinals, references and optional definition |
| Styled, style, style_with | md_style builds paragraphs, spans, hidden, replaced, footnotes, links, delimiter pairs and atoms in one region, with optional kinds and faces |
| AtomForm {Scheme, Relative, Prefix}, AtomRole {Button, Link}, AtomKind | md_atoms owns ordered names, match strings, form and role codes |
| AtomFace, Atoms, parse, is_empty, face, spoken | md_atoms reads kind and face JSON. Face lookup by source retains label, icon, title, color, backgroundColor, direction and ariaLabel. Zero kinds disables matching. Spoken mode substitutes accessible labels |
| Atom | md_recognize owns source range, kind index, source, href and default or resolved label |
| Provider {YouTube, X, Instagram, TikTok}, name, Embed, embed, video | md_embed owns provider name, id, original URL, frame and poster. md_video returns an extension predicate |
| Segment {Text, Image, Video, Embed, Table, Fence, Widget}, segments, segments_with_fences | md_segments owns text, caption, target, embed fields, cell rows, language or widget kind, body and closed flag. Split flag selects ordinary fences |
| plain, plain_with, plain_range | md_plain owns the clipped text with substituted labels. md_plain_stream reuses K tables for unconfigured ranges |
| Role {Ink, Code, Link, Marker, Quote}, Piece, AtomPiece, pieces, pieces_with, spoken | md_pieces owns text, scale, weight, italic, mono, strike, href, role, optional source range, indent, hang, optional atom metadata and spoken concatenation |
| ReplyRun, reply_runs | md_reply owns optional inert text, strong and code rows |
| Selection, selection | md_selection owns common formats, mixed bit, link and unavailable commands |
| Command {Bold, Italic, Code, Strike, Link, Heading, Bullet, Ordered, Task, Quote, CodeBlock, Footnote, Figure, Indent, Outdent, ToggleTask, Newline} | md_command maps toolbar names to tags in declaration order. The request owns the argument |
| Edit, edit, apply | md_edit owns sorted replacements, resulting selection and applied text |
| wire module, style, styled, json_string, command, edit, selection, selection_with | md_wire emits exact JSON from those rows, md_json quotes data, md_command validates names and arguments |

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
memory for Rust's analysis tables (about 33 GB peak RSS in a local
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
It needs no RUST_TREE and writes a separate build.json. The optional
`./check.sh bench` is a single paired video-suffix workload.

[run.py](oracle/run.py) joins the checked-in K modules in dependency order.
Omit oracle/replay when building a production-only unit. The vendored text
helper matches base snapshot 006. Both modes check the vendored file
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

The adapter starts with 4,096 to 12,288 words, except for an overlong
reply which needs only three. K can return a text segment or a single
unformatted paragraph using constant scratch. Plain text in the same
subset needs three words plus the returned bytes. General parsing counts
physical lines, reserves columns by operation and checks the size in u64
before writing. The segment functions accept any usize limit. Distances
in a K source slice fit u32, so larger limits saturate at u32::MAX.

A slice can contain at most u32::MAX elements. The host must be able to
lend storage for intermediates and output. A request exceeding a slice
or exhausting the final word loan can still fail in the adapter. Wasm32
also has a 32-bit address space. The K region owns no heap resources
and can be reused after consuming the result.

The non-JSON values use decimal fields terminated by a colon. Strings
carry a byte count followed by exactly those bytes. A semicolon ends a
variable group where needed. Piece scales and indents use f32 bits.
Segment borrows are byte offset and length pairs, with empty slices
normalized to zero. A source offset of 4294967295 introduces a decoded
owned destination string. [forward.rs](oracle/adapter/forward.rs) gives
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
exercise the adapter separately.

Rust owns the public values and converts field layouts. K runs each
operation, including provider name selection and face lookup. The adapter
maps a K-returned index to the corresponding borrowed Rust face. No
reference parser is linked into the integration overlay.

The committed [fault corpus](oracle/vectors.bin.gz) is regenerated and
compared after decompression. To reproduce the broader fault search use
the same environment, a scratch TMPDIR and the following command per
implementation module.

```sh
kmutate inline.lsrk --root . --run 'python3 oracle/fault.py'
```

The runner joins the source in the working copy, calls the Lean-checked
Wasm build and compares the stored vectors and private guard tests.
[Mutation counts](oracle/mutation-counts.tsv) describe the initial search.
[Second sweep](oracle/mutation-counts-2.tsv) records seed 5 with 24 edits
for entry, base and inline, and up to ten elsewhere.
[Third sweep](oracle/mutation-counts-3.tsv) uses seed 6 and samples
32 changes in stream, 12 in entry and up to six in each other file.
[Regression edits](oracle/mutation-tests.tsv) record the previously accepted
non-equivalent sites and the reviewer's additional faults. Positions are
one-based. The [equivalence ledger](mutation-survivors.tsv) explains
every remaining survivor.

Rust generates the expected Unicode alphanumeric transitions across the
entire scalar range at check time. The standalone K build consumes the
checked-in table without Rust. No platform math functions or NaN-producing
operations are needed for the finite scale and indentation calculations.

## Scaffolding

The oracle and check harness occupy 3,647 lines (3,625 under oracle
excluding adapter and data, plus 22 in check.sh). The adapter occupies
826 lines including installation and integration scripts. The two root
K test files add 64 lines. Counts use newline bytes and exclude the
compressed corpus and TSV data. None of these contribute to the source
coverage count. See [the audit response](AUDIT-RESPONSE.md) for the
new regressions and remaining resource limits.
