# Exact3 Markdown in K

Experimental interface for the Exact3 pin in [PORTING.md](../PORTING.md).
See [coverage.csv](coverage.csv) for implementation status. Shipping callers still use Rust.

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
| plain, plain_with, plain_range | md_plain owns the clipped text with substituted labels |
| Role {Ink, Code, Link, Marker, Quote}, Piece, AtomPiece, pieces, pieces_with, spoken | md_pieces owns text, scale, weight, italic, mono, strike, href, role, optional source range, indent, hang, optional atom metadata and spoken concatenation |
| ReplyRun, reply_runs | md_reply owns optional inert text, strong and code rows |
| Selection, selection | md_selection owns common formats, mixed bit, link and unavailable commands |
| Command {Bold, Italic, Code, Strike, Link, Heading, Bullet, Ordered, Task, Quote, CodeBlock, Footnote, Figure, Indent, Outdent, ToggleTask, Newline} | md_command maps toolbar names to tags in declaration order. The request owns the argument |
| Edit, edit, apply | md_edit owns sorted replacements, resulting selection and applied text |
| wire module, style, styled, json_string, command, edit, selection, selection_with | md_wire emits exact JSON from those rows, md_json quotes data, md_command validates names and arguments |

All public collection fields are ordered values. No Rust collection or parser
crosses the production interface. Rust under oracle is test scaffolding only.

## Reproduction

On the lane host, run the following from any directory.

```sh
source /Users/ccheever/k-port/lanes/markdown/lane-env.sh
cd "$LANE_ROOT/laser/examples/exact3/markdown"
./check.sh
./check.sh bench
```

The first command after changing directory replaces [evidence.json](evidence.json)
as checks finish. The last command is a separate, single paired video-suffix
workload. Both expect the lane's pinned Laser, Lean, Exact3 copy, clang,
Cargo, rustc, Python 3 and Node. The integration overlay uses macOS copy on
write and the offline locked workspace cache. The first setup of this lane
needed the permitted one-time Cargo fetch for ibex3 in scratch/cargo.
Keep that cache or supply an equivalently populated CARGO_HOME. The check
itself stays offline.

[run.py](oracle/run.py) joins modules in dependency order in scratch.
Omit oracle/replay when building a production-only unit. Two ABI entries
are available. The direct md_video takes a byte slice and returns 0 for
false, 1 for true or 2 for invalid UTF-8. For the other operations call

```
md_request(op, a, b, s, arg, kinds, faces, spoken, edit w) -> u32
```

The four input slices hold UTF-8 bytes. Other inputs are u32, except for
w, an exclusive slice of u32. Pass empty slices for unused fields.
Selections use a and b in UTF-16 units. For whole plain text use 0 and
4294967295. Optional atom configuration uses the same two JSON arrays as
Atoms::parse and a nonzero spoken flag for accessible labels.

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

Only status 0 publishes a result. Read one byte per word from w[2] up to
but excluding w[0]. On 1, discard all work and retry with more storage.
2 signals invalid UTF-8 and 3 signals an unsupported tag or invalid fields.
Discard all work on an ABI trap, with unknown progress. The adapter starts
with 8192 + 128 times source bytes + 64 times the combined other input bytes
in **words** and doubles on capacity refusal. This is a starting estimate.
The allocation must fit the 32-bit slice ABI. Supplied storage can be reused
immediately after consuming the result. The K region owns no heap resources.

The non-JSON values use decimal fields terminated by a colon. Strings
carry a byte count followed by exactly those bytes. A semicolon ends a
variable group where needed. Piece scales and indents use f32 bits.
Segment borrows are byte offset and length pairs, with empty slices
normalized to zero. A source offset of 4294967295 introduces a decoded
owned destination string. [forward.rs](oracle/adapter/forward.rs) gives
the complete field order for conversion in both directions.

## Evidence boundaries

The Rust harness generates vectors from the pinned source on each run.
The generated stream, per-arm logs, test literals, bindings, overlay and
mutants stay in scratch. The ledger uses cumulative evidence. Full native,
forced-check and Wasm runs cover the entire stream. Pilot coverage is
reported separately in [research.md](research.md). The adapter presents
the original declarations, maps Rust value fields, enum tags and borrowed
slices, and links K for the work. Rust retains construction and projection
of Rust values, including public map access. No reference implementation
is linked into the integration overlay. No shipping dependency is changed.

Scaffolding excluded from port totals is 1,005 lines in oracle/*.*,
749 lines under oracle/adapter and 11 lines of check.sh. The two K test
files add 35 test lines. The Unicode table is data. Regenerate it with
rustc on oracle/unicode.rs and compare its stdout to unicode.lsrk.
