# Text engine shared interfaces

Copy the named modules unchanged as siblings. Import a public record
from the file defining it. No function lends a durable pointer.
A caller owns each arena for one invocation. An append refuses a failed allocation.
See the return codes below. Discard unpublished work if a call traps. Tags and
field order below are frozen. Add a new type to change a layout.

## layout/corpus

Vendor [shared.lsrk](shared.lsrk) and
[shared/paragraph_runs.lsrk](shared/paragraph_runs.lsrk) as siblings.
The [importing examples](shared/paragraph_runs_test.lsrk) cover the
six source files listed in [SEAMS.tsv](SEAMS.tsv).

| Rust interface | K import and operation |
|---|---|
| BalancePolicy | Pass TeBalancePolicy and the greedy ends as a TeSpan to te_balance_request. On success, dispatch TeBalanceRequest to its select provider. Pass points, the retained ends slice, width and max_lines in order. |
| PlaceRule | Use TePlaceRule and te_place_applies with the omitted tag and development flag. Use 0xffffffff for no omission. In release all valid rules apply. |
| Paragraph runs | Append TeRun and TePlacedGlyph with the line block offset to te_paragraph_glyph_add in visual order. Read TeParagraphGlyph with rows.at(index) after checking index against rows.len. Use te_paragraph_position to update the three coordinates before publication. |

The balance call refuses a missing selector, a point count or span
that would overflow, fewer than two greedy lines, or more lines than
the cap or candidate count. A refusal leaves the request unchanged.
The caller retains and bounds-checks the end slice. The selector
owns the search. For suspension and chosen ends, also vendor
[shared/balance_poll.lsrk](shared/balance_poll.lsrk).

The 21 PlaceRule tags in ordinal order from zero are CollapsedBox,
NewlineRange, WrapBeforeNewline, TabRange, DirectionalMark,
DiscretionaryPiece, HyphenBeforeSpace, BreakSpacesLevel,
LeadingSpaceRun, SpaceAfterPlace, PlaceBetweenSpaces, SeparatedPlaces,
OverflowingWord, Collapsing, LeadingTrim, TrailingTrim, Reset, Wrap,
SoftHyphen, EndStays and RemovedBesideNext.

Each resolved row keeps the half-open logical byte range, bidi level
0 through 126, both independent source offsets and the actual placed
font and size bits. The glyph ID in this table addresses the producer's
glyph payload, including its cluster, advance and offsets. Retain that
payload through the last read. Use signed 1/64-pixel inline and block
positions and a line-relative baseline. The caller supplies the line
origin when translating to document coordinates. A failed append
leaves the arena unchanged. For logical lookup and per-cell levels,
vendor [shared/runs.lsrk](shared/runs.lsrk) and
[shared/levels.lsrk](shared/levels.lsrk).

## apple

For apple/src/tier2_text.rs vendor [shared.lsrk](shared.lsrk),
[shared/prepared_refs.lsrk](shared/prepared_refs.lsrk) and
[shared/text_pass.lsrk](shared/text_pass.lsrk) as siblings. Import
the record types in the consumer too. See the
[tests](shared/text_pass_test.lsrk) for complete call sequences.

| Rust interface | K form and data owner |
|---|---|
| Items | The items ID addresses a TeItems row. Keep its text, item, UTF-16 and release tables alive. For construction vendor [shared/item_rows.lsrk](shared/item_rows.lsrk). |
| PreparedCore and Prepared | Publish the TePreparedCore row ID with te_core_publish. The TePrepared descriptor carries that ID, settings and filter. Use the same TeCoreLease arena for every pass over this core. |
| LineOffer | te_offer_width returns TeLineOffer with zero indent and Layout filter. Explicit offers use tags 0 for Layout, 1 for MaxContent and 2 for MinContent. |
| Fitting result | te_pass_fit publishes TeTextBlockMetrics once. Read line_count, height and max_line_width in the TeTextPass row. A metrics-only pass can close here. |
| Line | te_pass_lines attaches a TeSpan of TeLine rows. te_pass_line returns a live row index or 0xffffffff. Each line retains its glyph and range tables. For visual glyphs vendor [shared/paragraph_runs.lsrk](shared/paragraph_runs.lsrk). |

Keep one append-only pass table and one lease table per layout.
Use the old table length as the pass index only if te_pass_open
succeeds. It checks the prepared core against the slot and acquires a
reference. Failed allocation returns it. A detached owner cannot
issue new loans. The producer must keep each referenced item, line
and glyph table immutable while borrowed.

Phase 1 retains the inputs, including width, indent and both filter
tags. Phase 2 makes the fit readable. Phase 3 also makes the shaped
lines readable. Supply the actual line table length as available.
The span must fit and its length must match the measured count.
The producer may supply the metrics from a materialized layout or
a prefix walk. The pass does not measure or shape text.

Call te_pass_close once at completion or cancellation. It retires the
pass in any live phase. Result 0 refuses a bad close, 1 retains the
core and 2 gives the final release to the caller. Drop the initial
owner with te_core_drop and owner set. Phase 0 is closed. Discard all
borrowed IDs on close. No pass index is recycled in the same layout.

## Flow.cells

Import [flow.lsrk](shared/flow.lsrk). TeFlowSlot carries an index, byte
start and packed scalar/tag in three u32 fields. It positions a TeCell
without changing the compact storage schema. The scalar uses 21 low
bits and the tag begins at bit 24.

* te_slot projects an already validated cell. te_slot_scalar,
  te_slot_place and te_slot_outside read the scalar, out-of-flow
  place and line-breaking status.
* te_slots_append checks the scalar, tag and ascending byte starts
  before appending to the caller's arena. te_slots_at requires a live
  index. te_slot_tag edits a detached row with a tag in 0 through 8.

See [the sibling tests](shared/flow_test.lsrk) and [the combined
result](shared/evidence.json). These are engine-local interface
commitments. Adoption for production requires separate evidence.

## Flow.sources / cell_styles / indices

[shared/columns.lsrk](shared/columns.lsrk)

`TeCellColumn` (byte: u32, limit: u32, source_start: u32, source_end: u32, style: u32)

`te_column_push`, `te_column_find`, `te_column_change`

Use te_column_push to store complete cell ranges and styles, te_column_find for the byte lower bound and te_column_change to replace the projected source and style. The arena owns a dense projection. The compact optional layout remains a caller decision.

## Independent source endpoints

[shared/mapped_sources.lsrk](shared/mapped_sources.lsrk) preserves a
source pair even when the end belongs to an earlier fragment. Use it
for collapsed text or authored item ranges. The ordered operations
above and in item_rows.lsrk still reject descending source coordinates.

* `te_mapped_column_push` appends a TeCellColumn. The first byte is
  zero. Each next cell starts at the previous limit and spans one
  through four bytes.
* `te_mapped_column_change` sets both source coordinates and style
  at a live index, preserving byte bounds. An absent index returns false.
* `te_mapped_item_add` appends a TeItem after the same byte, tag,
  atomic index, decoration and scalar checks as te_item_add.

An append validates a point through the ordered operation and writes
the original row before releasing the exclusive edit. A false result
leaves the arena unchanged. The caller owns both arenas and keeps
atomic rows live while any item refers to them.

## bidi::Paragraph

[shared/levels.lsrk](shared/levels.lsrk)

`TeLevelRow` (original: u32, resolved: u32, level: u32)

`te_level_add`, `te_level_resolve`, `te_level_get`

Use te_level_add for aligned original class, resolved class and optional level, te_level_resolve to update a resolution and te_level_get in place of Paragraph.level. Level 255 means absent. Empty tables return the base.

## PreparedCore / PreparedRef

[shared/prepared_refs.lsrk](shared/prepared_refs.lsrk)

`TeCoreLease` (core: u32, refs: u32, closed: u32)

`te_core_publish`, `te_core_acquire`, `te_core_drop`

Use te_core_publish, te_core_acquire and te_core_drop for PreparedCore identity, borrowing and the sole final release. Each borrower must drop exactly once. The caller owns the core data.

## Shaper / IsolatedShape

[shared/shape_wait.lsrk](shared/shape_wait.lsrk)

`TeShapeWait` (ticket: u32, action: u32, reply: u32, phase: u32)

`te_wait_new`, `te_wait_reply`, `te_wait_cancel`

Use te_wait_new for a pending isolated shape, te_wait_reply for exactly one matching completion and te_wait_cancel to reject late delivery. Actions 0 and 1 select validation and projection. Keep payloads in the layout owner's storage.

## BreakPoint / CssBreak

[shared/breaks.lsrk](shared/breaks.lsrk)

`TeBreakEntry` (byte: u32, kind: u32, lookahead: u32, restart: u32)

`te_break_store`, `te_break_lower`

Replace the CssBreak vector and compact BreakPoint projection with te_break_store and te_break_lower. Use state IDs for the saved lookahead and restart snapshots. Replace only the last equal byte during coalescing.

## Itemization.runs / InlineBox

[shared/runs.lsrk](shared/runs.lsrk)

`TeRunRange` (start: u32, end: u32, run: u32)

`TeBoxRange` (start: u32, end: u32, parent: u32, payload: u32, closed: u32)

`te_run_add`, `te_run_containing`, `te_box_enter`, `te_box_exit`

Use te_run_add and te_run_containing for nonoverlapping byte ranges. Replace the box stack with te_box_enter and te_box_exit. Use the returned row IDs for contexts. Keep the frozen run and box payloads behind their IDs.

## CachedRun / SafeBits

[shared/safety.lsrk](shared/safety.lsrk)

`TeRunSafety` (run: u32, tag: u32, inline_bits: u64, first: u32, count: u32)

`TeSafetyWord` (bits: u64)

`te_word_append`, `te_safety`, `te_safety_at`

Keep cached-run safety in TeRunSafety and append te_pack_safe heap words with te_word_append. Use te_safety for the four storage forms and te_safety_at in place of SafeBits::is_safe, including its unbounded AllSafe case.

## Work / checkpoint

[shared/checkpoints.lsrk](shared/checkpoints.lsrk)

`TeSchedule` (steps: u8, scheduled: u32, pending: u32)

`te_schedule`, `te_charge_poll`, `te_resume_poll`

Replace Work polling with te_schedule, te_charge_poll and te_resume_poll. Drive the charged operation only when the poll returns ready. A pending poll retains the steps modulo 256 and resumes once without charging again. The release handle stays with layout.

## Line / PlacedGlyph / PlacedInline

[shared/placements.lsrk](shared/placements.lsrk)

`TePlacement` (tag: u32, payload: u32, start: u32, end: u32, pen: i32, baseline: i32)

`TePlacementSpan` (first: u32, count: u32, sealed: u32)

`te_placements_open`, `te_place`, `te_placements_seal`, `te_placement`

Use te_placements_open at the beginning of a line, te_place for glyph, atomic, inline and text-range IDs (tags 0 through 3), then te_placements_seal before publishing the contiguous span. te_placement resolves local indices. Glyphs and keys stay in their source arenas.

## Items / ItemKind / AtomicCell

[shared/item_rows.lsrk](shared/item_rows.lsrk)

`te_atomic_add`, `te_item_add`, `te_item_atomic`

Use te_atomic_add to allocate a TeAtomicCell before te_item_add. The item arena uses the frozen TeItem fields and ItemKind tags. te_item_atomic resolves tag 4, refusing stale indices. Keep box payloads in the caller's box table.

## PaintJob / Ends

[shared/paint_state.lsrk](shared/paint_state.lsrk)

`TePaintTrim` (first: u32, end: u32, fit: u32, places: u32, hyphen: u32, phase: u32)

`te_paint_trim`, `te_paint_take`, `te_paint_cancel`

Start te_paint_trim before paint/ends.te_end_open, then use te_paint_take once on the completed TeEndCursor to publish fit, trailing places and the hyphen into the slot phase. te_paint_cancel invalidates an unfinished trim. Keep each cursor paired with its own job.

## Parts<T> / retirement queue

[shared/retirement.lsrk](shared/retirement.lsrk)

`TeReleasePage` (id: u32, count: u32, last: u32)

`TeReleaseHead` (next: u32)

`te_retire_page`, `te_retire_front`, `te_retire_commit`

Use te_retire_page for each full 256-row Parts page and the final tail after core/parts. te_retire_front borrows its ID. Only te_retire_commit following owner acknowledgement advances the FIFO. Keep a distinct queue per owner and payload type.

## SpacedHyphen / Following

[shared/discretionary.lsrk](shared/discretionary.lsrk)

`TeDiscretionary` (cell: u32, end: u32, width: f64, glyphs: u32, following: u32)

`te_hyphen_add`, `te_hyphen_find`

Store the ordered SpacedHyphen entries via te_hyphen_add. te_hyphen_find replaces PreparedRef::spaced_hyphen, including the paragraph-end exception. Following uses Rust declaration order. The glyph handle belongs to the shaping owner.

## BalanceSelector / BalanceSearch

[shared/balance_poll.lsrk](shared/balance_poll.lsrk)

`TeMeasurePair` (left: u32, right: u32, pending: u32)

`TeSelectedEnd` (point: u32)

`te_pair_begin`, `te_pair_ready`, `te_choice_push`, `te_choice_valid`

Use te_pair_begin to preserve the measured candidate pair across pending polls. The forced-prefix mismatch returns 2 for infinite cost. te_pair_ready consumes only that pair. te_choice_push and te_choice_valid check the selector output against the greedy count and terminal candidate.

## BreakInput / strict / segmentation

[shared/projection.lsrk](shared/projection.lsrk)

`TeProjectedByte` (visible: u32, original: u32, mode: u32)

`te_project_byte`, `te_project_strict`, `te_project_original`

Populate the BreakInput byte map with te_project_byte, recording the original boundary for each visible scalar and terminal sentinel. Use te_project_original for segmentation replies and te_project_strict for CJ classification. Modes 0 to 3 are auto, loose, normal and strict.

## Exclusions

[shared/bands.lsrk](shared/bands.lsrk)

`TeExclusionBand` (left: i32, right: i32)

`TeBandProbe` (index: u32, pending: u32)

`te_band_add`, `te_band_probe`, `te_band_reply`

Use te_band_add for the exclusion callback's intervals in discovery order. te_band_probe returns 0 for full width, 1 for a tab-dependent measurement and 2 for exhaustion. te_band_reply advances only on a failed fit. Keep the closed empty-prefix fallback at the first interval.

## Alignment.groups / by_inline

[shared/alignment_map.lsrk](shared/alignment_map.lsrk)

`TeGroupEntry` (box_id: u32, parent: u32, anchor: u32, down: f64, zero: u32, one: u32)

`te_group_root`, `te_group_for`, `te_group_open`, `te_group_shift`

Use te_group_root for the strut and te_group_open for each inline. Replace by_inline lookups with te_group_for and update resolved down shifts through te_group_shift. Each group links to its parent and nearest anchoring ancestor.

## Pieces.indices / descendant_fragments

[shared/piece_map.lsrk](shared/piece_map.lsrk)

`TePieceKey` (child: u32, part: u32, value: u32, zero: u32, one: u32)

`te_piece_value`, `te_piece_insert`

Use one TePieceKey arena for Pieces.indices with part zero. Give each piece its own descendant_fragments arena, keyed by child and part. te_piece_insert returns 1 on insertion, 0 on duplicate and 2 on allocation refusal. te_piece_value returns -1 on a miss.

## bidi::Status / isolate links

[shared/isolates.lsrk](shared/isolates.lsrk)

`TeBidiStatus` (level: u32, direction: u32, isolate: u32)

`TeIsolateLink` (cell: u32, outer: u32, mate: u32)

`te_status_push`, `te_status_pop`, `te_isolate_enter`, `te_isolate_close`

Use te_status_push and te_status_pop for the explicit status stack. A PDF cannot remove an isolate or the root. te_isolate_enter and te_isolate_close maintain the matching PDI and outer link. Use each new link index as the next stack head.

## ParagraphState / CachedLine / Restart

[shared/cache_rows.lsrk](shared/cache_rows.lsrk)

`TeRestartKey` (bidi: u32, breaker: u32, lookahead: u32, script: u32, next: u32, previous: u32, boxes: u32)

`TeSavedLine` (epoch: u64, core: u32, start: u32, end: u32, valid: u32, key: TeRestartKey)

`te_cache_line`, `te_cache_match`

Use te_cache_line for CachedLine in each paragraph generation. te_cache_match requires the saved restart fields and the exact canonical IDs for compatible bidi state, break snapshots and box stack. Acquire a core loan before insertion and drop it on refusal or retirement.

## StyledSource.pieces

[shared/source_pieces.lsrk](shared/source_pieces.lsrk)

`TeSourcePiece` (start: u32, end: u32, style: u32, kind: u32, payload: u32)

`TeInsertion` (first: u32, cut: u32, end: u32, style: u32)

`te_source_piece`, `te_source_split`

Use te_source_piece for ordered StyledSource rows and te_source_split for insertion_split at an empty edit range. Marker kinds 1 and 2 mark box edges. Zero denotes ordinary source. The returned cut takes the style at the first deepest nesting.

## LineCursor / visitor

[shared/visitor.lsrk](shared/visitor.lsrk)

`TeWalkVisit` (cell: u32, count: u32, width: i32, estimated: u32, mode: u32)

`TeVisitedRange` (id: u32, from_cell: u32, next_cell: u32)

`te_walk_open`, `te_visit_line`

Use te_walk_open to select metrics only or range publication. te_visit_line advances the cursor once, accumulates exactness and maximum width, and records the range ID when requested. The caller keeps the LineRange arena and applies the layout owner's height arithmetic.

## UTF8 scan loan

[shared/utf8_loan.lsrk](shared/utf8_loan.lsrk)

`TeLoanByte` (value: u8)

`TeScanLoan` (epoch: u64, length: u32, live: u32)

`te_loan_copy`, `te_loan_same`, `te_loan_byte`

Use te_loan_copy once after base_validate in core/scan. Retain the epoch and immutable snapshot, compare renewed loans with te_loan_same and read through te_loan_byte. End the loan by dropping the owner arena. No host pointers survive a call.

## Caller contracts

Place the named sources beside the caller. The following imports also
need the listed siblings. Always import a record directly from its
defining module, even when the only use is an inferred result.

| Import | Additional siblings |
|---|---|
| [mapped_sources.lsrk](shared/mapped_sources.lsrk) | [shared.lsrk](shared.lsrk), [columns.lsrk](shared/columns.lsrk) and [item_rows.lsrk](shared/item_rows.lsrk) |
| [item_rows.lsrk](shared/item_rows.lsrk) | [shared.lsrk](shared.lsrk), which defines TeItem and TeAtomicCell |
| [paint_state.lsrk](shared/paint_state.lsrk) | [ends.lsrk](paint/ends.lsrk) and [flow.lsrk](shared/flow.lsrk) |
| [ends.lsrk](paint/ends.lsrk) | [flow.lsrk](shared/flow.lsrk) |

Construct lists with their own append functions and read them through
immutable loans. Do not reorder rows or mutate tree links through
another view. Keep handles local to the allocating owner. Resolve
foreign IDs before calling. Do not recycle a slot while a span,
request, cached line or snapshot still refers to it. Numeric record
fields describe a state. The records alone cannot extend its lifetime.
A false result from a polling function may mean pending work.

| Call or state | Required convention |
|---|---|
| Columns, breaks and discretionary ranges | Byte offsets and ends are in logical order. Mapped source coordinates are independent. A search returning the arena length points past the end. Check equality separately for an exact lower-bound hit. |
| Bidi levels | Classes use the 23-value local encoding. Level 255 denotes removal. For the explicit stack, direction 0 means neutral, 1 means left and 2 means right. Keep the root until disposal. |
| Boxes and isolates | Supply the current head or 0xffffffff for the root. On entry retain the appended index. After successful closure restore its parent or outer index. Each stack is local to a traversal. |
| Core leases | Slots are append-only. The initial reference belongs to Prepared. Detach once with owner set. Drop each acquired loan once. Only result 2 permits reclamation. A failed acquisition returns 0xffffffff. |
| Shape wait | Reserve 0xffffffff for an absent reply. Phases 0, 1, 2 and 3 mean waiting, validate, project and cancelled respectively. Only the matching ticket may finish a wait. |
| Run safety | Tags 0, 1, 2 and 3 mean all unsafe, all safe, inline and heap. Match the frozen run to the word range. Partial flags never imply a safe suffix. |
| Work and release | A false charge poll leaves a single pending continuation. Resume before consuming additional work. A page may include repeated payload IDs. Use the slot as well as the ID when acknowledging release. |
| Placements and paint | Append exclusively to one open span at a time. Keep the trim cursor paired with the same job and flow until the slot phase. |
| Item payloads | Style and box references belong to the input tables. Item kind 4 refers to a row in the same atomic arena. Kind 8 carries a scalar. |
| Balance and bands | Keep the forced prefix, candidate count, origin and band list fixed over a pending request. On a successful fit consume the selected index. On failure probe the next one. |
| Projection | The visible and original columns contain boundary starts and a terminal boundary. Restoration returns -1 on a miss. The callback receives a checked row index. |
| Group and piece trees | Preserve the original arena order and child links. Use the group count for a missing group and -1 for a missing piece. Piece insertion has a separate refusal code 2. |
| Cache and source | Restart IDs must be interned by exact compatibility, including the complete ordered box stack. Never compare hashes alone. A missing insertion run returns the piece count. |
| Visitor | A successful visit commits the next cursor. Consume each published ID once. A failed append leaves the cursor unchanged. |
| Scan | Start from a fresh arena and zeroed loan. Validate UTF-8 before copying. An invalid or expired byte read returns 256. Drop the snapshot after its last consumer. |

Each test is named after its module with the suffix `_test.lsrk`.
Use [the shared check](shared/evidence.json) to identify the exact files
tested together. [The publication ledger](shared/checks.tsv) records
the earlier builds. For example, a fresh sample for an edited module
can be run from the crate directory with a private scratch TMPDIR and
`python3 oracle/shared_mutate.py 5 columns`. Preserve unchanged samples.
