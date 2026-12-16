# exact-text handoff at fa6a2bcc

The lead freezes [shared.lsrk](shared.lsrk) and writes the root files, vendor,
core and the combined oracle. Other writers work under their group name,
including group-local oracle, adapter fragments, coverage rows and evidence.
One writer owns each row below, including extension methods, in-file tests
and private storage. Paths omit text/engine/ and .rs. The integration order
is top to bottom. Groups can start independently against K fixtures of the
inputs listed here. Drop fixtures when linking producers. No Rust substitute
for a missing producer. The lead reconciles requests to extend the schema.

## Groups and interfaces

[GROUPS.tsv](GROUPS.tsv) fixes the path assignments and records lane status.
All groups can start against the frozen schema. External inputs include
base 007, text/tables, layout budget, styles, units and lengths. The bidi
writer owns CSS tailoring, itemize owns shaping and paint owns pieces and
alignment. Put shared requests under `## For the lead` in your NOTES.md.
Check [LEAD-NOTES.md](LEAD-NOTES.md) on each merge. Supply a check.sh at
the group root and keep one coverage row per owned Rust file. The
lead table at the crate root covers core. The aggregate is in REPORT.md.
List production K paths in build order in join.txt,
one path per line relative to your group. Keep tests and vendor copies
separate from production paths. List additional arena helpers and owner
declarations in native.txt. The joined program includes them on both
targets. Compile the host bindings of each owner separately in your
check. The lead supplies the common dependencies.

| Group | Files | Needs | Provides |
|---|---|---|---|
| core | src/lib, src/work, src/grapheme, src/linebreak, tests/unicode_conformance, tests/support/mod | - | TeWork, chunked parts, grapheme boundaries, UAX 14 tokens, states and opportunities. Lead combines Unicode results with bidi. Test support stays Rust. |
| flow | src/items, src/whitespace, tests/collapse_normal | core | te_items_push and te_items_push_text collect TeItem with its source map. te_inline_update owns the open stack transitions. te_phase_one produces TeFlow and TeCell tables. te_phase_two returns trailing tag. te_collapse_normal returns borrowed or owned UTF-8. |
| bidi | src/bidi, src/bidi/sequence, src/linebreak/css | core, flow | te_resolve and te_resume publish TeParagraph from bytes with optional base or TeCheckpoint. te_visual_step advances TeVisualOrder by one transition, yielding TeVisualLine. Supply L1/L2 and class vectors to core. te_tailored consumes bytes, TeCssLineBreakConfig and word offsets. te_for_flow consumes flow, styles, clusters, restart and place flags, requests segmentation, returns TeCssBreak and LaSegmentation spans. |
| itemize | src/itemize, src/itemize/fallback_tests, src/shaping | core, flow, bidi | te_itemize_steps consumes flow, styles, paragraph and clusters, asks for fallback ranges. Publish TeItemization with committed_through, run, context, edge and box tables. te_isolated_steps consumes TeRun, target range, TeEdges and style. Produce LaShapeInput requests, project validated replies. te_cached_run_new, te_cached_run_on_line supply glyph spans or TeIsolatedShape. |
| prepare | src/lines/prepared, src/lines/prepare, src/lines/scheduling_tests, tests/prepared_footprint | core, flow, bidi, itemize | te_preparation_step consumes items, styles, settings, shaper replies and budget. Publish TePreparedCore and TePrepared. Provide offer/filter, edit, rare data, metrics and prefix queries. Use settings and hyphen operations from selection at integration. |
| paint | src/lines/pieces, src/lines/paint/alignment, src/lines/paint, src/lines/paint/ends, src/lines/paint/fast, src/lines/paint/tests | core, flow, bidi, itemize, prepare | te_alignment_step updates TeSlot attachments and TeExtent. te_pieces_step consumes TeLeaf in visual order and publishes TePlacedInline rows. te_check_simple_ltr returns optional TeSimpleLtrSlice. te_paint_step drives TePaintJob for a prepared range, origin, block and available width. Publish TeLine and its four spans. Own floor. |
| selection | src/lines, src/lines/hyphen, src/lines/balance, src/lines/tests, tests/place_rule, tests/css_text_and_shaping | prepare, paint | te_settings_admit, te_following, te_classify_candidate and TeMeasure helpers first. te_line_job_next and te_balanced_lines_next consume offers, exclusion bands, search replies and budget. Own ceil, fmod, intrinsic widths and the line driver. |
| walk | src/lines/walk, tests/walk_and_tight | prepare, paint, selection | te_prepared_core_next_line_exact and fast consume TeLineCursor and offer. Deliver TeLineRange, TeWalkOutcome, TeTextBlockMetrics and tight-width answer. Own round. |
| edit | src/edit, src/edit/source, tests/inline_edits, tests/streaming_edits | flow, bidi, prepare, selection | te_paragraph_state_apply_in_environment consumes TeEditReceipt and environment. Publish TeReflowMetrics and replacement paragraph or TeEditError. |

Link selection's leaf routines before prepare, then the selection driver after
paint. For mutual polling use requests, never recursive callbacks. Each group
tests its own outgoing requests, refusal, release, and resume. The lead links
the adapters for exact-text and exact-text-balance. The latter supplies a
search provider, never a dependency of the engine.

## Shared data and linkage

Use Te types, te_ functions, TE_ constants and test_te_ tests. Prefix private
names with the group too. Public names are indexed in README. Use the sibling
import `from "shared.lsrk" import TeCell` in a flat native build directory.
The file has only public integer records. All shared sums use tagged rows.
No functions, private invariants, nested records, pointers or live slices
belong there. Private working records belong to their writer. The owner
checks tags and bounds before constructing or accepting any private state.

* Use declaration order from zero for Rust variants, including PlaceRule,
  ItemKind, BreakKind and Joining. Encode flags as 0/1. Cell holds a 21-bit
  scalar and CellTag at bit 24. For ItemKind, payload is a table index for
  boxes and atomics, scalar for control, flag for empty, zero otherwise.
  Edges and boundary masks use start bit 0, end bit 1. Use tt_ ordinals
  for Unicode properties, 255 for absent grapheme class or bidi level,
  0xffffffff for absent break class. A token's byte is in the input slice.
* Half-open ranges use u32 indices. Aggregate byte totals are u64. Layout
  units are signed i32 at 64 per pixel. Store float fields by bits, keep
  raw glyph words, use nearest-even arithmetic and disable contraction.
  A plural collection field names a TeSpan in its owner's domain. A span
  addresses contiguous rows of that type. An object field names a row,
  including font, layout, style, vertical align, failure and provider IDs.
  Reserve 0xffffffff for absent row IDs. ID zero is valid. Options over
  unrestricted scalars use an optional row. TeOpportunity and TeCssBreak
  name TeBreakState rows before and after lookahead, both retained.
* Use sibling imports for the 78 shared records on native64 and
  wasm32. Stage shared.lsrk unchanged beside every caller and provider
  in scratch. Both must import the named types, including returned
  types and nested field types. Stage base text and the used sibling
  modules beside them. Build the caller with
  `"$LASER" build unit.lsrk --target=native64 --release --lean --emit-abi api`
  or `"$LASER" build unit.lsrk --target=wasm32 --release --lean -o unit.wasm`.
  Run `"$LASER" test unit.lsrk --json` on the entry containing tests.
  [The probe](oracle/row_probe.py) passes every frozen type by value,
  returns it, edits it, and lends two local rows for exclusive edits.
  All 380 fields round-trip. Import both Inner and Outer for nested
  records. Private scratch rows belong in their producer.
* Keep a sum and its match together. A group needing the same cases
  across modules should use the existing tagged rows. A persistent
  owner may import its record declarations but must return scalars
  or write to an output loan. Numeric row slices cannot contain a bool
  field or take a mutable subrange. See [the current probes](BLOCKERS.md#record-imports-on-3214567e).
  The combined native ABI and arena owners still use the ordered
  source join for private helpers, sums and one exported library.
  Order is base text, Unicode ROM and table functions (oracle/assemble.py),
  vendor/layout/shared.lsrk and used layout helpers, shared.lsrk, shared
  modules and groups as above. Run `./check.sh build` to verify and
  compile that source with Lean for native64 and wasm32 without the
  Rust workspace or test suites. Use `./check.sh` for the full check.
  To inspect the source alone, run `TMPDIR="$scratch" python3 oracle/groups.py`
  in an existing absolute scratch directory. Remove only resolved imports.
  The generator checks names and compares its inputs with the production
  K files on disk. Keep group sources at the top of their directory.
  Update the group manifest with each new source. The lead adds core
  sources in the [base assembly](oracle/assemble.py), [retirement
  adapter](oracle/retire.py) or [group assembly](oracle/groups.py).
  Keep all vendor files unchanged. The portable binding includes
  every shared module and the layout schema once. Itemize supplies
  storage.lsrk in native.txt and the TeItemizeBuffer owner separately
  in buffer.lsrk. The joined builder registers that owner explicitly.
* te_work_due_chunk(edit work: TeWork, n: u32) returns bool, as does
  te_work_due(edit work: TeWork). Save a pending bit before yielding, then
  execute that charged operation once on resume. te_grapheme_advance(edit
  state: TeGraphemeState, cp: u32) returns bool for a validated scalar.
  te_grapheme_boundaries(text: Slice[u8], edit dst: Slice[u32]) returns
  i64 count, -1 for malformed text, -2 for capacity. The terminator counts.
  te_break_push(edit state: TeBreakState, token: TeToken) updates history.
  te_break_allows(state: TeBreakState, right, next, after: TeToken) returns
  bool. Use absent class on missing lookahead. te_mandatory(cls: u32)
  returns bool. te_token(byte, cp: u32, strict: bool) classifies a scalar.
  Keep CM/ZWJ absorption in te_push_token.
* For jobs pass the immutable input descriptors then their read tables,
  editable cursor, work and private output tables. Return TeStatus with
  tag 0 ready, 1 pending, 2 request, 3 refused, 4 cancelled. Detail names
  result, request or refusal. Written counts published rows. Remaining
  reports caller credit. TeRequest/TeReply tags are 0 fallback, 1 shape,
  2 segmentation, 3 metrics, 4 exclusion, 5 balance, 6 measure, 7 retire.
  Match generation and outstanding request before consuming a reply once.

## Ownership

One paragraph session owns the arenas and generation checks. Builders reserve
before linking. The items owner invalidates UTF-16 and extends any existing contiguous
view on append. Preparation takes items and owns unpublished analysis, page chains,
shape tickets and TeWork through suspension. The outer poll charges one
LaBudget unit before polling, never on an empty budget. Inner work yields
on every 256th step or crossing chunk. Paint has its own 128-step bound.
Synchronous calls finish the same transitions. Do not retain loans across polls.

Preparation transfers one hold on an immutable core to the offer owner.
Offers, line jobs and edit caches retain before sharing and release once.
The core owns flow, bidi, break and run tables, glyphs, prefixes, metrics
and optional edit and rare data. A paint candidate owns scratch, temporary
shapes and staged line arrays until selection accepts or discards it.
Selection transfers the accepted line to its reader. Walk borrows the core.
Balance owns candidates and fallback lines. The edit owner keeps the previous
epoch and all line holds until the new window and suffix validate, then
swaps and retires displaced holds. On refusal or cancellation discard only
staged work, cancel tickets and enqueue owned chunks for the layout drain.
Only the final holder releases child tables. Reserve retirement entries before
unlinking. A trap invalidates unpublished state and leaves the charge unknown.
