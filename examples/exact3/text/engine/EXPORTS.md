# Text engine shared interfaces

Copy the named modules unchanged as siblings. Import a public record
from the file defining it. No function lends a durable pointer.
A caller owns each arena for one invocation. A failed allocation
returns false. Discard unpublished work if a call traps. Tags and
field order below are frozen. Add a new type to change a layout.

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
