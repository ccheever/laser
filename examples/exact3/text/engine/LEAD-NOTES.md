# Text engine integration

The frozen interface and join order are in [PLAN.md](PLAN.md).
The lead owns core, shared modules and integration. Each group lane
owns its directory, coverage and evidence. Run the group checks in
scratch. Flow has a separate lane. Bidi and Itemize report all five of their
source rows complete at rung 3. Shipping Rust remains in use.
[GROUPS.tsv](GROUPS.tsv) controls assignment. The 37 paths are disjoint.
A row under needs lists dependencies. All groups can start now.
See [BLOCKERS.md](BLOCKERS.md) for the remaining host operations.
For the latest group and integrated results see [REPORT.md](REPORT.md).
The original 78 declarations and the new sibling layouts are frozen.
On 3214567e all 78 records pass as arguments, editable values,
results and numeric row loans. Import each returned type and all
nested types explicitly in the consumer. The [recipe](PLAN.md#shared-data-and-linkage)
lists the remaining restrictions. Keep the sibling filenames
when staging a caller. Direct parent imports are refused. The linked
program keeps arena functions internal to each invocation.
The line totals in SEAMS.tsv are the initial dependency footprint.
Published means the producer can be imported. Adopted means a waiting
row uses it in the checked integration. Other consumers may still be
pending. These states do not authorize replacing shipping Rust.

The assembly follows GROUPS.tsv. Keep the native owners and their
separate release paths when linking. Function manifests cover the
joined engine binding. The instrumented test build checks successful
returns and the owner tests check admission, cancellation and drop.
The test harness retains Rust access to typed payloads across yields.
A replacement must preserve their lifetimes and the queue order.

## Joined build for integration

Use `./check.sh build` from the crate root. At 2eb275736a the
integration branch includes the build mode and Itemize's new buffer.
The independent source check found the missing owner registration.
The lead now joins TeItemizeBuffer as the seventh owner. Keep
the [build recipe](PLAN.md#shared-data-and-linkage) and production
source manifests current.

## Replies at 2eb275736a

* Itemize's isolated check passed with 764 vectors and 33 tests on
  each native arm and Wasm. Seven more storage tests passed on each.
  All 44 targeted records matched the fresh scratch keys. Both source
  rows are complete and all eight fallback tests replay. The group
  is marked done. Keep the Rust host for loans and shaper calls.

* [Itemize](itemize/NOTES.md) may use the published shared modules
  in portable functions. The [portable binding](oracle/assemble.py)
  includes the same sibling set as the joined build and one copy of
  the layout declarations. Keep storage.lsrk in native.txt. The
  itemize buffer remains a separate host binding.
* Physical line counts are accepted for 810, 409 and 667. The group
  check runs in isolation with its snapshot dependencies and returns
  evidence from ENGINE_SCRATCH/itemize. The parent reads that file
  after a successful run and leaves your tracked evidence untouched.
* Keep the original harness versions with the recorded Flow and
  Itemize checks. The [pinned scripts](oracle/group_fixtures/README.md)
  only run inside those two scratch directories. Changes to the
  aggregate build should not invalidate a sample of unchanged K.

## Flow

The [flow contract](flow/README.md) now includes the projected cell
page, shape indices, optional table selection and byte-index lookup.
The joined unit supplies these functions through the flow manifests.
Pass completed rows and sorted edges to the query helpers. Keep typed
box and atomic payloads in the producer until the last borrower retires.
Bidi supplies the edge control sequence as UTF-8 to TeItemsOwner.append
with virtual_edge set. The virtual sequence has a zero-width source
range. No shared layout change is needed.

## Replies for the merge at 9103dc16d5

* [Flow](flow/NOTES.md) requested ItemKind coverage. The
  [joint probe](oracle/call_probe.rs) calls glyphless_interval on Tab,
  four more kinds and the cell-to-item projection. It also replaces
  the public edge list with one containing the maximum native key.
* Flow can now store a collapsed space or an authored tab with
  source `100..3` using [mapped sources](shared/mapped_sources.lsrk).
  The [probe](oracle/call_probe.rs) checks both Rust projections.
  Keep the ordered constructors for callers with a single source.
  The new operations preserve both offsets and the same row layouts.
* [Layout requests](NEEDS.md#flow-and-layout) cover borrowed views,
  exact authored percentages, public edits and segmented positions.
* [Bidi](bidi/NOTES.md) requested physical line counts. The lead counts
  newline bytes for all 37 rows, including the three bidi counts of
  1,014, 171 and 697. Group tables written by older runners can still
  include the final empty field. Please use physical counts on refresh.
  The staged direction and CSS bindings each retain their own release
  path. The [token probe](oracle/token_probe.rs) checks the incremental
  token API independently of the new CSS path.

## Import by group

The paths below identify consumers. A published interface can still
need a caller migration. Only coverage.csv establishes a completed row.

### core

* Import [shared/levels.lsrk](shared/levels.lsrk) for `tests/unicode_conformance.rs`. Use te_level_add for aligned original class, resolved class and optional level, te_level_resolve to update a resolution and te_level_get in place of Paragraph.level. Level 255 means absent. Empty tables return the base.
* Import [shared/checkpoints.lsrk](shared/checkpoints.lsrk) for `src/work.rs`, `src/linebreak.rs`, `src/grapheme.rs`. Replace Work polling with te_schedule, te_charge_poll and te_resume_poll. Drive the charged operation only when the poll returns ready. A pending poll retains the steps modulo 256 and resumes once without charging again. The release handle stays with layout.
* Import [shared/retirement.lsrk](shared/retirement.lsrk) for `src/work.rs`. Use te_retire_page for each full 256-row Parts page and the final tail after core/parts. te_retire_front borrows its ID. Only te_retire_commit following owner acknowledgement advances the FIFO. Keep a distinct queue per owner and payload type.
* Import [shared/projection.lsrk](shared/projection.lsrk) for `src/linebreak.rs`. Populate the BreakInput byte map with te_project_byte, recording the original boundary for each visible scalar and terminal sentinel. Use te_project_original for segmentation replies and te_project_strict for CJ classification. Modes 0 to 3 are auto, loose, normal and strict.
* Import [shared/isolates.lsrk](shared/isolates.lsrk) for `tests/unicode_conformance.rs`. Use te_status_push and te_status_pop for the explicit status stack. A PDF cannot remove an isolate or the root. te_isolate_enter and te_isolate_close maintain the matching PDI and outer link. Use each new link index as the next stack head.
* [shared/utf8_loan.lsrk](shared/utf8_loan.lsrk) remains available for `src/grapheme.rs` and `src/linebreak.rs` callers that need an owned immutable snapshot of a bounded input. The new [window adapter](oracle/adapter/scan.rs) holds the same immutable Rust str for every loan. Call te_window_open once and renew from job.at for status 3. Preserve job, both states and work across a checkpoint or strictness request. The snapshot API has a u32 length and cannot hold an arbitrary native str.

### flow

In the [integrated comparison](REPORT.md#cost-and-blockers), 4,096
inline edges reached 1,385,208 live requested bytes. At that point
393,216 bytes were in the K store and 991,992 used the Rust allocator.
Check when the typed projection can be borrowed or materialized once.
Keep authored percentages, generation keys, public borrowing and
release order intact. The measurement does not isolate each vector.

TeItemsOwner keeps the inline stack across calls. The lead keeps a
separate [borrowed stack replay](queries.json). Public edge queries use
the group's compact keys when possible. A [full-width cursor](core/edges.lsrk)
handles wide offsets and the open and resume queries. Supply the
current edge count per borrow and read kind and paint only in phase 3.

* Import [shared/flow.lsrk](shared/flow.lsrk) for `src/items.rs`, `src/whitespace.rs`. Use te_slot for the existing Cell projection, te_slots_append and te_slots_at for the ordered cell store, and te_slot_scalar, te_slot_place and te_slot_outside for predicates. The paint end walk now reads by K request, keeps a TeEndCursor and calls te_end_tick and te_end_finish in paint/ends.lsrk. This removes the host trim restoration and phase machine from lines/paint/ends.rs.
* Import [shared/mapped_sources.lsrk](shared/mapped_sources.lsrk) for `src/items.rs`, `src/whitespace.rs`. Stage shared.lsrk, columns.lsrk and item_rows.lsrk beside it. Replace the direct columns.push in te_flow_seal with te_mapped_column_push and the direct rows.push in te_items_append with te_mapped_item_add. Use te_mapped_column_change for source and style edits. Retain the byte checks and the caller's payload tables.
* Import [shared/columns.lsrk](shared/columns.lsrk) for `src/items.rs`, `src/whitespace.rs`. Use te_column_push to store complete cell ranges and styles, te_column_find for the byte lower bound and te_column_change to replace the projected source and style. The arena owns a dense projection. The compact optional layout remains a caller decision.
* Import [shared/checkpoints.lsrk](shared/checkpoints.lsrk) for `src/whitespace.rs`. Replace Work polling with te_schedule, te_charge_poll and te_resume_poll. Drive the charged operation only when the poll returns ready. A pending poll retains the steps modulo 256 and resumes once without charging again. The release handle stays with layout.
* Import [shared/item_rows.lsrk](shared/item_rows.lsrk) for `src/items.rs`, `src/whitespace.rs`. Use te_atomic_add to allocate a TeAtomicCell before te_item_add. The item arena uses the frozen TeItem fields and ItemKind tags. te_item_atomic resolves tag 4, refusing stale indices. Keep box payloads in the caller's box table.
* Import [shared/retirement.lsrk](shared/retirement.lsrk) for `src/items.rs`, `src/whitespace.rs`. Use te_retire_page for each full 256-row Parts page and the final tail after core/parts. te_retire_front borrows its ID. Only te_retire_commit following owner acknowledgement advances the FIFO. Keep a distinct queue per owner and payload type.

### bidi

In the [owner profile](research.md#cost-of-the-merged-owners), the CSS
arenas held 376,576 of 522,472 bytes at the layout peak. Preparation
had the same peak. Profile the lifetimes of the projection, slots,
columns and segment tables before changing capacities. Preserve all
live rows across pending requests. Direction separately held 237,440
of 278,960 bytes in the bidi workload. The harness measures the owner
total and cannot identify individual arenas.

* Import [shared/flow.lsrk](shared/flow.lsrk) for `src/linebreak/css.rs`. Use te_slot for the existing Cell projection, te_slots_append and te_slots_at for the ordered cell store, and te_slot_scalar, te_slot_place and te_slot_outside for predicates. The paint end walk now reads by K request, keeps a TeEndCursor and calls te_end_tick and te_end_finish in paint/ends.lsrk. This removes the host trim restoration and phase machine from lines/paint/ends.rs.
* Import [shared/columns.lsrk](shared/columns.lsrk) for `src/linebreak/css.rs`. Use te_column_push to store complete cell ranges and styles, te_column_find for the byte lower bound and te_column_change to replace the projected source and style. The arena owns a dense projection. The compact optional layout remains a caller decision.
* Import [shared/levels.lsrk](shared/levels.lsrk) for `src/bidi.rs`, `src/bidi/sequence.rs`. Use te_level_add for aligned original class, resolved class and optional level, te_level_resolve to update a resolution and te_level_get in place of Paragraph.level. Level 255 means absent. Empty tables return the base.
* Import [shared/breaks.lsrk](shared/breaks.lsrk) for `src/linebreak/css.rs`. Replace the CssBreak vector and compact BreakPoint projection with te_break_store and te_break_lower. Use state IDs for the saved lookahead and restart snapshots. Replace only the last equal byte during coalescing.
* Import [shared/checkpoints.lsrk](shared/checkpoints.lsrk) for `src/bidi.rs`, `src/bidi/sequence.rs`, `src/linebreak/css.rs`. Replace Work polling with te_schedule, te_charge_poll and te_resume_poll. Drive the charged operation only when the poll returns ready. A pending poll retains the steps modulo 256 and resumes once without charging again. The release handle stays with layout.
* Import [shared/projection.lsrk](shared/projection.lsrk) for `src/linebreak/css.rs`. Populate the BreakInput byte map with te_project_byte, recording the original boundary for each visible scalar and terminal sentinel. Use te_project_original for segmentation replies and te_project_strict for CJ classification. Modes 0 to 3 are auto, loose, normal and strict.
* Import [shared/isolates.lsrk](shared/isolates.lsrk) for `src/bidi.rs`, `src/bidi/sequence.rs`. Use te_status_push and te_status_pop for the explicit status stack. A PDF cannot remove an isolate or the root. te_isolate_enter and te_isolate_close maintain the matching PDI and outer link. Use each new link index as the next stack head.

### itemize

* Import [shared/flow.lsrk](shared/flow.lsrk) for `src/itemize.rs`. Use te_slot for the existing Cell projection, te_slots_append and te_slots_at for the ordered cell store, and te_slot_scalar, te_slot_place and te_slot_outside for predicates. The paint end walk now reads by K request, keeps a TeEndCursor and calls te_end_tick and te_end_finish in paint/ends.lsrk. This removes the host trim restoration and phase machine from lines/paint/ends.rs.
* Import [shared/columns.lsrk](shared/columns.lsrk) for `src/itemize.rs`. Use te_column_push to store complete cell ranges and styles, te_column_find for the byte lower bound and te_column_change to replace the projected source and style. The arena owns a dense projection. The compact optional layout remains a caller decision.
* Import [shared/levels.lsrk](shared/levels.lsrk) for `src/itemize.rs`. Use te_level_add for aligned original class, resolved class and optional level, te_level_resolve to update a resolution and te_level_get in place of Paragraph.level. Level 255 means absent. Empty tables return the base.
* Import [shared/shape_wait.lsrk](shared/shape_wait.lsrk) for `src/itemize.rs`, `src/shaping.rs`. Use te_wait_new for a pending isolated shape, te_wait_reply for exactly one matching completion and te_wait_cancel to reject late delivery. Actions 0 and 1 select validation and projection. Keep payloads in the layout owner's storage.
* Import [shared/runs.lsrk](shared/runs.lsrk) for `src/itemize.rs`. Use te_run_add and te_run_containing for nonoverlapping byte ranges. Replace the box stack with te_box_enter and te_box_exit. Use the returned row IDs for contexts. Keep the frozen run and box payloads behind their IDs.
* Import [shared/safety.lsrk](shared/safety.lsrk) for `src/shaping.rs`. Keep cached-run safety in TeRunSafety and append te_pack_safe heap words with te_word_append. Use te_safety for the four storage forms and te_safety_at in place of SafeBits::is_safe, including its unbounded AllSafe case.
* Import [shared/checkpoints.lsrk](shared/checkpoints.lsrk) for `src/itemize.rs`. Replace Work polling with te_schedule, te_charge_poll and te_resume_poll. Drive the charged operation only when the poll returns ready. A pending poll retains the steps modulo 256 and resumes once without charging again. The release handle stays with layout.
* Import [shared/item_rows.lsrk](shared/item_rows.lsrk) for `src/itemize.rs`. Use te_atomic_add to allocate a TeAtomicCell before te_item_add. The item arena uses the frozen TeItem fields and ItemKind tags. te_item_atomic resolves tag 4, refusing stale indices. Keep box payloads in the caller's box table.

### prepare

* Import [shared/flow.lsrk](shared/flow.lsrk) for `src/lines/prepare.rs`, `src/lines/prepared.rs`. Use te_slot for the existing Cell projection, te_slots_append and te_slots_at for the ordered cell store, and te_slot_scalar, te_slot_place and te_slot_outside for predicates. The paint end walk now reads by K request, keeps a TeEndCursor and calls te_end_tick and te_end_finish in paint/ends.lsrk. This removes the host trim restoration and phase machine from lines/paint/ends.rs.
* Import [shared/columns.lsrk](shared/columns.lsrk) for `src/lines/prepared.rs`. Use te_column_push to store complete cell ranges and styles, te_column_find for the byte lower bound and te_column_change to replace the projected source and style. The arena owns a dense projection. The compact optional layout remains a caller decision.
* Import [shared/levels.lsrk](shared/levels.lsrk) for `src/lines/prepare.rs`, `src/lines/prepared.rs`. Use te_level_add for aligned original class, resolved class and optional level, te_level_resolve to update a resolution and te_level_get in place of Paragraph.level. Level 255 means absent. Empty tables return the base.
* Import [shared/prepared_refs.lsrk](shared/prepared_refs.lsrk) for `src/lines/prepare.rs`, `src/lines/prepared.rs`. Use te_core_publish, te_core_acquire and te_core_drop for PreparedCore identity, borrowing and the sole final release. Each borrower must drop exactly once. The caller owns the core data.
* Import [shared/shape_wait.lsrk](shared/shape_wait.lsrk) for `src/lines/prepare.rs`. Use te_wait_new for a pending isolated shape, te_wait_reply for exactly one matching completion and te_wait_cancel to reject late delivery. Actions 0 and 1 select validation and projection. Keep payloads in the layout owner's storage.
* Import [shared/breaks.lsrk](shared/breaks.lsrk) for `src/lines/prepare.rs`, `src/lines/prepared.rs`. Replace the CssBreak vector and compact BreakPoint projection with te_break_store and te_break_lower. Use state IDs for the saved lookahead and restart snapshots. Replace only the last equal byte during coalescing.
* Import [shared/runs.lsrk](shared/runs.lsrk) for `src/lines/prepare.rs`, `src/lines/prepared.rs`. Use te_run_add and te_run_containing for nonoverlapping byte ranges. Replace the box stack with te_box_enter and te_box_exit. Use the returned row IDs for contexts. Keep the frozen run and box payloads behind their IDs.
* Import [shared/safety.lsrk](shared/safety.lsrk) for `src/lines/prepare.rs`, `src/lines/prepared.rs`. Keep cached-run safety in TeRunSafety and append te_pack_safe heap words with te_word_append. Use te_safety for the four storage forms and te_safety_at in place of SafeBits::is_safe, including its unbounded AllSafe case.
* Import [shared/checkpoints.lsrk](shared/checkpoints.lsrk) for `src/lines/prepare.rs`, `src/lines/scheduling_tests.rs`. Replace Work polling with te_schedule, te_charge_poll and te_resume_poll. Drive the charged operation only when the poll returns ready. A pending poll retains the steps modulo 256 and resumes once without charging again. The release handle stays with layout.
* Import [shared/item_rows.lsrk](shared/item_rows.lsrk) for `src/lines/prepare.rs`. Use te_atomic_add to allocate a TeAtomicCell before te_item_add. The item arena uses the frozen TeItem fields and ItemKind tags. te_item_atomic resolves tag 4, refusing stale indices. Keep box payloads in the caller's box table.
* Import [shared/retirement.lsrk](shared/retirement.lsrk) for `src/lines/prepare.rs`, `src/lines/scheduling_tests.rs`. Use te_retire_page for each full 256-row Parts page and the final tail after core/parts. te_retire_front borrows its ID. Only te_retire_commit following owner acknowledgement advances the FIFO. Keep a distinct queue per owner and payload type.
* Import [shared/discretionary.lsrk](shared/discretionary.lsrk) for `src/lines/prepare.rs`. Store the ordered SpacedHyphen entries via te_hyphen_add. te_hyphen_find replaces PreparedRef::spaced_hyphen, including the paragraph-end exception. Following uses Rust declaration order. The glyph handle belongs to the shaping owner.

### paint

* Import [shared/flow.lsrk](shared/flow.lsrk) for `src/lines/paint.rs`, `src/lines/paint/ends.rs`, `src/lines/paint/fast.rs`, `src/lines/pieces.rs`. Use te_slot for the existing Cell projection, te_slots_append and te_slots_at for the ordered cell store, and te_slot_scalar, te_slot_place and te_slot_outside for predicates. The paint end walk now reads by K request, keeps a TeEndCursor and calls te_end_tick and te_end_finish in paint/ends.lsrk. This removes the host trim restoration and phase machine from lines/paint/ends.rs.
* Import [shared/columns.lsrk](shared/columns.lsrk) for `src/lines/paint.rs`, `src/lines/paint/fast.rs`. Use te_column_push to store complete cell ranges and styles, te_column_find for the byte lower bound and te_column_change to replace the projected source and style. The arena owns a dense projection. The compact optional layout remains a caller decision.
* Import [shared/levels.lsrk](shared/levels.lsrk) for `src/lines/paint.rs`, `src/lines/paint/fast.rs`. Use te_level_add for aligned original class, resolved class and optional level, te_level_resolve to update a resolution and te_level_get in place of Paragraph.level. Level 255 means absent. Empty tables return the base.
* Import [shared/prepared_refs.lsrk](shared/prepared_refs.lsrk) for `src/lines/paint.rs`, `src/lines/paint/ends.rs`, `src/lines/paint/fast.rs`, `src/lines/pieces.rs`, `src/lines/paint/alignment.rs`. Use te_core_publish, te_core_acquire and te_core_drop for PreparedCore identity, borrowing and the sole final release. Each borrower must drop exactly once. The caller owns the core data.
* Import [shared/shape_wait.lsrk](shared/shape_wait.lsrk) for `src/lines/paint.rs`. Use te_wait_new for a pending isolated shape, te_wait_reply for exactly one matching completion and te_wait_cancel to reject late delivery. Actions 0 and 1 select validation and projection. Keep payloads in the layout owner's storage.
* Import [shared/breaks.lsrk](shared/breaks.lsrk) for `src/lines/paint.rs`, `src/lines/paint/fast.rs`. Replace the CssBreak vector and compact BreakPoint projection with te_break_store and te_break_lower. Use state IDs for the saved lookahead and restart snapshots. Replace only the last equal byte during coalescing.
* Import [shared/runs.lsrk](shared/runs.lsrk) for `src/lines/paint.rs`, `src/lines/paint/alignment.rs`, `src/lines/paint/fast.rs`, `src/lines/pieces.rs`. Use te_run_add and te_run_containing for nonoverlapping byte ranges. Replace the box stack with te_box_enter and te_box_exit. Use the returned row IDs for contexts. Keep the frozen run and box payloads behind their IDs.
* Import [shared/safety.lsrk](shared/safety.lsrk) for `src/lines/paint.rs`, `src/lines/paint/fast.rs`. Keep cached-run safety in TeRunSafety and append te_pack_safe heap words with te_word_append. Use te_safety for the four storage forms and te_safety_at in place of SafeBits::is_safe, including its unbounded AllSafe case.
* Import [shared/placements.lsrk](shared/placements.lsrk) for `src/lines/paint.rs`, `src/lines/paint/fast.rs`. Use te_placements_open at the beginning of a line, te_place for glyph, atomic, inline and text-range IDs (tags 0 through 3), then te_placements_seal before publishing the contiguous span. te_placement resolves local indices. Glyphs and keys stay in their source arenas.
* Import [shared/paint_state.lsrk](shared/paint_state.lsrk) for `src/lines/paint.rs`, `src/lines/paint/ends.rs`. Start te_paint_trim before paint/ends.te_end_open, then use te_paint_take once on the completed TeEndCursor to publish fit, trailing places and the hyphen into the slot phase. te_paint_cancel invalidates an unfinished trim. Keep each cursor paired with its own job.
* Import [shared/discretionary.lsrk](shared/discretionary.lsrk) for `src/lines/paint.rs`. Store the ordered SpacedHyphen entries via te_hyphen_add. te_hyphen_find replaces PreparedRef::spaced_hyphen, including the paragraph-end exception. Following uses Rust declaration order. The glyph handle belongs to the shaping owner.
* Import [shared/alignment_map.lsrk](shared/alignment_map.lsrk) for `src/lines/paint/alignment.rs`, `src/lines/paint.rs`. Use te_group_root for the strut and te_group_open for each inline. Replace by_inline lookups with te_group_for and update resolved down shifts through te_group_shift. Each group links to its parent and nearest anchoring ancestor.
* Import [shared/piece_map.lsrk](shared/piece_map.lsrk) for `src/lines/pieces.rs`, `src/lines/paint.rs`. Use one TePieceKey arena for Pieces.indices with part zero. Give each piece its own descendant_fragments arena, keyed by child and part. te_piece_insert returns 1 on insertion, 0 on duplicate and 2 on allocation refusal. te_piece_value returns -1 on a miss.

### selection

* Import [shared/flow.lsrk](shared/flow.lsrk) for `src/lines.rs`, `src/lines/hyphen.rs`, `src/lines/balance.rs`, `tests/place_rule.rs`. Use te_slot for the existing Cell projection, te_slots_append and te_slots_at for the ordered cell store, and te_slot_scalar, te_slot_place and te_slot_outside for predicates. The paint end walk now reads by K request, keeps a TeEndCursor and calls te_end_tick and te_end_finish in paint/ends.lsrk. This removes the host trim restoration and phase machine from lines/paint/ends.rs.
* Import [shared/columns.lsrk](shared/columns.lsrk) for `src/lines.rs`, `src/lines/hyphen.rs`, `tests/place_rule.rs`. Use te_column_push to store complete cell ranges and styles, te_column_find for the byte lower bound and te_column_change to replace the projected source and style. The arena owns a dense projection. The compact optional layout remains a caller decision.
* Import [shared/levels.lsrk](shared/levels.lsrk) for `src/lines.rs`, `src/lines/hyphen.rs`, `src/lines/tests.rs`. Use te_level_add for aligned original class, resolved class and optional level, te_level_resolve to update a resolution and te_level_get in place of Paragraph.level. Level 255 means absent. Empty tables return the base.
* Import [shared/prepared_refs.lsrk](shared/prepared_refs.lsrk) for `src/lines.rs`, `src/lines/hyphen.rs`, `src/lines/balance.rs`, `src/lines/tests.rs`. Use te_core_publish, te_core_acquire and te_core_drop for PreparedCore identity, borrowing and the sole final release. Each borrower must drop exactly once. The caller owns the core data.
* Import [shared/shape_wait.lsrk](shared/shape_wait.lsrk) for `src/lines.rs`, `src/lines/balance.rs`, `tests/css_text_and_shaping.rs`. Use te_wait_new for a pending isolated shape, te_wait_reply for exactly one matching completion and te_wait_cancel to reject late delivery. Actions 0 and 1 select validation and projection. Keep payloads in the layout owner's storage.
* Import [shared/breaks.lsrk](shared/breaks.lsrk) for `src/lines.rs`, `src/lines/balance.rs`. Replace the CssBreak vector and compact BreakPoint projection with te_break_store and te_break_lower. Use state IDs for the saved lookahead and restart snapshots. Replace only the last equal byte during coalescing.
* Import [shared/runs.lsrk](shared/runs.lsrk) for `src/lines.rs`. Use te_run_add and te_run_containing for nonoverlapping byte ranges. Replace the box stack with te_box_enter and te_box_exit. Use the returned row IDs for contexts. Keep the frozen run and box payloads behind their IDs.
* Import [shared/safety.lsrk](shared/safety.lsrk) for `src/lines.rs`. Keep cached-run safety in TeRunSafety and append te_pack_safe heap words with te_word_append. Use te_safety for the four storage forms and te_safety_at in place of SafeBits::is_safe, including its unbounded AllSafe case.
* Import [shared/placements.lsrk](shared/placements.lsrk) for `src/lines.rs`, `src/lines/balance.rs`. Use te_placements_open at the beginning of a line, te_place for glyph, atomic, inline and text-range IDs (tags 0 through 3), then te_placements_seal before publishing the contiguous span. te_placement resolves local indices. Glyphs and keys stay in their source arenas.
* Import [shared/paint_state.lsrk](shared/paint_state.lsrk) for `src/lines.rs`, `src/lines/balance.rs`. Start te_paint_trim before paint/ends.te_end_open, then use te_paint_take once on the completed TeEndCursor to publish fit, trailing places and the hyphen into the slot phase. te_paint_cancel invalidates an unfinished trim. Keep each cursor paired with its own job.
* Import [shared/discretionary.lsrk](shared/discretionary.lsrk) for `src/lines/hyphen.rs`. Store the ordered SpacedHyphen entries via te_hyphen_add. te_hyphen_find replaces PreparedRef::spaced_hyphen, including the paragraph-end exception. Following uses Rust declaration order. The glyph handle belongs to the shaping owner.
* Import [shared/balance_poll.lsrk](shared/balance_poll.lsrk) for `src/lines/balance.rs`, `src/lines.rs`. Use te_pair_begin to preserve the measured candidate pair across pending polls. The forced-prefix mismatch returns 2 for infinite cost. te_pair_ready consumes only that pair. te_choice_push and te_choice_valid check the selector output against the greedy count and terminal candidate.
* Import [shared/projection.lsrk](shared/projection.lsrk) for `tests/css_text_and_shaping.rs`. Populate the BreakInput byte map with te_project_byte, recording the original boundary for each visible scalar and terminal sentinel. Use te_project_original for segmentation replies and te_project_strict for CJ classification. Modes 0 to 3 are auto, loose, normal and strict.
* Import [shared/bands.lsrk](shared/bands.lsrk) for `src/lines.rs`. Use te_band_add for the exclusion callback's intervals in discovery order. te_band_probe returns 0 for full width, 1 for a tab-dependent measurement and 2 for exhaustion. te_band_reply advances only on a failed fit. Keep the closed empty-prefix fallback at the first interval.

### walk

* Import [shared/flow.lsrk](shared/flow.lsrk) for `src/lines/walk.rs`. Use te_slot for the existing Cell projection, te_slots_append and te_slots_at for the ordered cell store, and te_slot_scalar, te_slot_place and te_slot_outside for predicates. The paint end walk now reads by K request, keeps a TeEndCursor and calls te_end_tick and te_end_finish in paint/ends.lsrk. This removes the host trim restoration and phase machine from lines/paint/ends.rs.
* Import [shared/columns.lsrk](shared/columns.lsrk) for `src/lines/walk.rs`. Use te_column_push to store complete cell ranges and styles, te_column_find for the byte lower bound and te_column_change to replace the projected source and style. The arena owns a dense projection. The compact optional layout remains a caller decision.
* Import [shared/prepared_refs.lsrk](shared/prepared_refs.lsrk) for `src/lines/walk.rs`. Use te_core_publish, te_core_acquire and te_core_drop for PreparedCore identity, borrowing and the sole final release. Each borrower must drop exactly once. The caller owns the core data.
* Import [shared/shape_wait.lsrk](shared/shape_wait.lsrk) for `src/lines/walk.rs`. Use te_wait_new for a pending isolated shape, te_wait_reply for exactly one matching completion and te_wait_cancel to reject late delivery. Actions 0 and 1 select validation and projection. Keep payloads in the layout owner's storage.
* Import [shared/breaks.lsrk](shared/breaks.lsrk) for `src/lines/walk.rs`. Replace the CssBreak vector and compact BreakPoint projection with te_break_store and te_break_lower. Use state IDs for the saved lookahead and restart snapshots. Replace only the last equal byte during coalescing.
* Import [shared/safety.lsrk](shared/safety.lsrk) for `src/lines/walk.rs`. Keep cached-run safety in TeRunSafety and append te_pack_safe heap words with te_word_append. Use te_safety for the four storage forms and te_safety_at in place of SafeBits::is_safe, including its unbounded AllSafe case.
* Import [shared/paint_state.lsrk](shared/paint_state.lsrk) for `src/lines/walk.rs`. Start te_paint_trim before paint/ends.te_end_open, then use te_paint_take once on the completed TeEndCursor to publish fit, trailing places and the hyphen into the slot phase. te_paint_cancel invalidates an unfinished trim. Keep each cursor paired with its own job.
* Import [shared/visitor.lsrk](shared/visitor.lsrk) for `src/lines/walk.rs`. Use te_walk_open to select metrics only or range publication. te_visit_line advances the cursor once, accumulates exactness and maximum width, and records the range ID when requested. The caller keeps the LineRange arena and applies the layout owner's height arithmetic.

### edit

* Import [shared/flow.lsrk](shared/flow.lsrk) for `src/edit.rs`, `tests/inline_edits.rs`. Use te_slot for the existing Cell projection, te_slots_append and te_slots_at for the ordered cell store, and te_slot_scalar, te_slot_place and te_slot_outside for predicates. The paint end walk now reads by K request, keeps a TeEndCursor and calls te_end_tick and te_end_finish in paint/ends.lsrk. This removes the host trim restoration and phase machine from lines/paint/ends.rs.
* Import [shared/columns.lsrk](shared/columns.lsrk) for `src/edit.rs`. Use te_column_push to store complete cell ranges and styles, te_column_find for the byte lower bound and te_column_change to replace the projected source and style. The arena owns a dense projection. The compact optional layout remains a caller decision.
* Import [shared/levels.lsrk](shared/levels.lsrk) for `src/edit.rs`. Use te_level_add for aligned original class, resolved class and optional level, te_level_resolve to update a resolution and te_level_get in place of Paragraph.level. Level 255 means absent. Empty tables return the base.
* Import [shared/prepared_refs.lsrk](shared/prepared_refs.lsrk) for `src/edit.rs`. Use te_core_publish, te_core_acquire and te_core_drop for PreparedCore identity, borrowing and the sole final release. Each borrower must drop exactly once. The caller owns the core data.
* Import [shared/shape_wait.lsrk](shared/shape_wait.lsrk) for `src/edit.rs`. Use te_wait_new for a pending isolated shape, te_wait_reply for exactly one matching completion and te_wait_cancel to reject late delivery. Actions 0 and 1 select validation and projection. Keep payloads in the layout owner's storage.
* Import [shared/breaks.lsrk](shared/breaks.lsrk) for `src/edit.rs`. Replace the CssBreak vector and compact BreakPoint projection with te_break_store and te_break_lower. Use state IDs for the saved lookahead and restart snapshots. Replace only the last equal byte during coalescing.
* Import [shared/runs.lsrk](shared/runs.lsrk) for `src/edit.rs`. Use te_run_add and te_run_containing for nonoverlapping byte ranges. Replace the box stack with te_box_enter and te_box_exit. Use the returned row IDs for contexts. Keep the frozen run and box payloads behind their IDs.
* Import [shared/safety.lsrk](shared/safety.lsrk) for `src/edit.rs`. Keep cached-run safety in TeRunSafety and append te_pack_safe heap words with te_word_append. Use te_safety for the four storage forms and te_safety_at in place of SafeBits::is_safe, including its unbounded AllSafe case.
* Import [shared/placements.lsrk](shared/placements.lsrk) for `src/edit.rs`, `tests/inline_edits.rs`. Use te_placements_open at the beginning of a line, te_place for glyph, atomic, inline and text-range IDs (tags 0 through 3), then te_placements_seal before publishing the contiguous span. te_placement resolves local indices. Glyphs and keys stay in their source arenas.
* Import [shared/item_rows.lsrk](shared/item_rows.lsrk) for `src/edit/source.rs`, `src/edit.rs`, `tests/inline_edits.rs`. Use te_atomic_add to allocate a TeAtomicCell before te_item_add. The item arena uses the frozen TeItem fields and ItemKind tags. te_item_atomic resolves tag 4, refusing stale indices. Keep box payloads in the caller's box table.
* Import [shared/balance_poll.lsrk](shared/balance_poll.lsrk) for `src/edit.rs`. Use te_pair_begin to preserve the measured candidate pair across pending polls. The forced-prefix mismatch returns 2 for infinite cost. te_pair_ready consumes only that pair. te_choice_push and te_choice_valid check the selector output against the greedy count and terminal candidate.
* Import [shared/bands.lsrk](shared/bands.lsrk) for `src/edit.rs`. Use te_band_add for the exclusion callback's intervals in discovery order. te_band_probe returns 0 for full width, 1 for a tab-dependent measurement and 2 for exhaustion. te_band_reply advances only on a failed fit. Keep the closed empty-prefix fallback at the first interval.
* Import [shared/cache_rows.lsrk](shared/cache_rows.lsrk) for `src/edit.rs`, `src/edit/source.rs`, `tests/inline_edits.rs`. Use te_cache_line for CachedLine in each paragraph generation. te_cache_match requires the saved restart fields and the exact canonical IDs for compatible bidi state, break snapshots and box stack. Acquire a core loan before insertion and drop it on refusal or retirement.
* Import [shared/source_pieces.lsrk](shared/source_pieces.lsrk) for `src/edit/source.rs`, `src/edit.rs`, `tests/inline_edits.rs`. Use te_source_piece for ordered StyledSource rows and te_source_split for insertion_split at an empty edit range. Marker kinds 1 and 2 mark box edges. Zero denotes ordinary source. The returned cut takes the style at the first deepest nesting.

## External callers

* layout/corpus can vendor [paragraph_runs.lsrk](shared/paragraph_runs.lsrk)
  beside the frozen [engine schema](shared.lsrk). The
  [contract](EXPORTS.md#layoutcorpus) covers the balance request,
  development placement overrides, visual glyph positions, logical
  run ranges and source endpoints. Keep the provider and glyph
  payloads live for the duration of the loan.
* apple can vendor [text_pass.lsrk](shared/text_pass.lsrk) with
  [prepared_refs.lsrk](shared/prepared_refs.lsrk) and the
  [engine schema](shared.lsrk). See the [pass contract](EXPORTS.md#apple)
  for measurement-only passes, visible line loans and final release.
