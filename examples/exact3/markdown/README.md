# Exact3 Markdown in K

Experimental interface for the Exact3 pin in [PORTING.md](../PORTING.md).
See [coverage.csv](coverage.csv) for implementation status. Shipping callers still use Rust.

## Interface and ownership

A synchronous call borrows UTF-8 bytes and UTF-16 selection endpoints.
K validates text, allocates rows and strings in a resettable word region,
and releases them together at return. K alone advances cursors and publishes
the ordered result. The caller supplies raw storage, retains the source,
and owns the returned prefix until reuse. Discard unpublished storage on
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
