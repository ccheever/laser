# Requests for other owners

The counts refer to the whole waiting files. They overlap. Paths in
the table are relative to text/engine. A host service keeps its own
representation. The engine needs safe access to replies and release
events. It will carry IDs, ranges and explicit continuation state.

| Owner | Rust type | K interface needed | Waiting files | Lines |
|---|---|---|---|---:|
| exact-layout (layout/api) | ShapeParagraph | An immutable text loan and byte-range reads by paragraph ID, plus retain and release across a pending task | src/items.rs, src/whitespace.rs, src/linebreak/css.rs, src/itemize.rs, src/shaping.rs, src/lines/prepare.rs, src/lines/prepared.rs, src/lines/paint.rs, src/lines/paint/fast.rs, src/lines.rs, src/lines/walk.rs, src/edit.rs | 9,172 |
| exact-layout (layout/api) | TextStyle, FontStyle, FontId, Direction, VerticalAlign | Read-only resolved style and face tables keyed by checked IDs, including white-space mode and used line height | src/items.rs, src/whitespace.rs, src/linebreak/css.rs, src/itemize.rs, src/lines/prepare.rs, src/lines/prepared.rs, src/lines/paint.rs, src/lines/paint/fast.rs, src/lines/paint/alignment.rs, src/lines.rs, src/lines/hyphen.rs, src/lines/walk.rs, src/edit.rs, tests/css_text_and_shaping.rs | 9,909 |
| exact-layout (layout/api) | Shaper, ShapeRequest, ShapeTicket, ShaperCapabilities, ShapeFailure | Issue, resume and cancel a batch on a particular host. Include fallback windows, word boundaries and metrics with caller context | src/shaping.rs, src/linebreak/css.rs, src/itemize.rs, src/lines/prepare.rs, src/lines/paint.rs, src/lines.rs, src/lines/balance.rs, src/lines/walk.rs, src/edit.rs, tests/css_text_and_shaping.rs | 8,007 |
| exact-layout (layout/api) | Glyph, FontMetrics, ShapedRun | Borrow clusters, advances, safety flags and face metrics by ticket until retirement. Publish or cancel exactly once | src/shaping.rs, src/lines/prepare.rs, src/lines/prepared.rs, src/lines/paint.rs, src/lines/paint/fast.rs, src/lines/paint/alignment.rs, src/lines/hyphen.rs, src/lines.rs, src/lines/walk.rs | 6,468 |
| exact-layout (layout/api) | FragmentArena, Budget | An owner-scoped typed release queue and a charged drain that can cancel a pending job without synchronously dropping its entire payload | src/work.rs, src/items.rs, src/whitespace.rs, src/lines/prepare.rs, src/lines/scheduling_tests.rs, src/lines/paint.rs, src/lines/pieces.rs | 4,053 |
| exact-layout (layout/api) | NodeKey, LineSelectionExtension, LineTextRange, LineGlyph, LineAtomic, LineRecord | Validate a key against its generation and publish typed line fragments with a reversible transfer on refusal | src/items.rs, src/lines/paint.rs, src/lines/pieces.rs, src/lines/paint/fast.rs, src/lines/hyphen.rs, src/lines.rs, src/edit.rs, src/edit/source.rs, tests/inline_edits.rs | 5,540 |

## Existing dependencies

The layout owner supplies the frozen shared declarations, text
paragraph functions and queue operations under vendor/layout. The
engine uses the published paragraph code in the flow replay and
the real graph code for retirement. Layout's current session functions
in text/shaper.lsrk and shaping.lsrk are private. Their private
records and host lifetimes cannot be imported as public siblings.
Keep these requests open until the owner publishes that surface.
Use layout/unit for LayoutUnit and text/tables for Unicode classes.
No local duplicate of these external records is a stable export.

## Flow and layout

The [flow lane](flow/NOTES.md) needs the following operations for
items.rs and whitespace.rs.

* Layout must expose both coefficient words and the exponent of
  AuthoredPercentage. A rounded fraction cannot reconstruct the input.
* Retain the concrete ShapeParagraph and its UTF-8 data while a Flow
  borrows them. Return the last release to the layout arena.
* The engine needs an ordered typed Item loan and a text loan until the
  next exclusive access. Public edge and cell changes must update or
  invalidate the sealed columns before a later read.
* Segmented item bytes and paragraph output need checked u64 positions.
  The wide source mapping already preserves exceptional endpoints.
  Current shared byte and column endpoints are still u32.
