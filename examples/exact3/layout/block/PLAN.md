# exact-layout-block file assignments

The lead owns this directory's root files, vendor, combined oracle, adapter
assembly and the geometry group, including bands and trim. Each row below has **one writer**. Work under
the group name, including private K types, test support, oracle, adapter
fragments, coverage rows and evidence. Do not modify sibling groups, upstream
types or original Rust tests. The lead merges the rows after exercising the
connections. The reference is Exact3 fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f.

[GROUPS.tsv](GROUPS.tsv) gives the same assignments with complete paths
and local dependencies for the coordinator. [aggregate.csv](aggregate.csv) lists all paths and their
current status. Each writer keeps a single coverage.csv for its assigned
paths. The lead's [ledger](coverage.csv) covers geometry only. The joined
check validates ownership and rebuilds the aggregate. Ready means a writer can
start with K fixtures. Only integrated evidence can raise a coverage row.
In each group an optional SOURCES file lists production .lsrk paths relative
to that group, in order. The [root runner](oracle/groups.py) otherwise
selects sorted production paths, omitting oracle, fixtures, tests, vendor,
test sources, bench and wasm files. It runs sibling group checks from the same
relative directories in disposable copies so their working files stay
untouched. It collects check failures and still builds the joined library. Omit shared and vendored sources from group lists. Keep the
original files unchanged and include them once at the crate join.

## Frozen exchange schema v1

[shared.lsrk](shared.lsrk) is the only block schema. SHA-256
`22a130529e6c6fea2a9a501e0222aedb1893ba9fae1dfd5cdcb88d779e37010c`.
Use Lb for types, lb_ for functions, LB_ for constants and test_lb_ for tests.
Prefix private helpers with the group too. A private cursor or arena row never
crosses the group boundary. Request additions through the lead.

On compiler 2f0700f0 all 34 records pass between modules as read-only
arguments and results, with identical layouts. oracle/groups.py checks
every field after the round trip on the native three-arm graph and in
Wasm. Stage shared.lsrk unchanged alongside each consumer and producer.
Both sides must explicitly import the signature types, for example
`from "shared.lsrk" import LbBandEdges`, before importing functions.
Use public fixed-width integer records and functions with read-only
inputs and no contracts or projections across that boundary. Scalars
and slices still work. Shared sums are tagged integer rows. Keep checked
constructors in the owner. See [the original schema design](../../../../llp/0040.001.000-native-record-imports.rfc.md#schema-only-revision).

Build and test sibling modules directly for both native and Wasm.
The projection in bands/project.lsrk passes LbBandEdges to the sibling
packer. The bounded Wasm index imports both shared.lsrk and edges.lsrk.
For edited records, arenas, nested La types and the standalone native
owner ABI, join in scratch. Include the layout/api schema
once, unit and needed API core per its plan, then the text/engine schema and
used services per its plan, block shared once, group sources below, finally
tests or host adapter exports. Skip unused dependencies. Omit only resolved
sibling imports. Never duplicate Lu, La, Te or Lb types. The standalone native
owner can share K operations with a joined caller by lending its storage to
those same functions. No Rust logic at this boundary.

## Dependency order and interfaces

Files are relative to layout/block with .rs omitted. Unqualified names live
in src/. Tests inside a file travel with that file. Needs refer to production
connections. All groups can start against local K inputs and explicit replies
now. Keep fixture producers out of integrated builds, record gaps and test
refusals. Cross-cutting suites need the full assembly to count as replayed.

| Group | Files | Needs | K supplied |
|---|---|---|---|
| geometry (lead, done) | bands, geometry, logical, tests/ratio_sizing, tests/features/length_math, margin_trim, tests/features/margin_trim | unit, API lengths, style and tree | LbBands.add(side, x, y, width, height) returns success, edges(top, bottom) and free(ox, oy, top, bottom, width, direction) return two packed i32s, next_bottom(y) returns i64. lb_metrics_new(style, space, calc) produces LbMetrics or diagnostic. Supply lb_sides, lb_block_margins, lb_join, lb_margin, lb_sum, predicates, sizing and contributions. lb_axis_side_indices, lb_logical_size, origin and orthogonal space transforms, vertical finalization. lb_clear_float_run, lb_intrinsic_child_contribution, lb_record_intrinsic_float and lb_record_intrinsic_child advance the frame projection. lb_try_answer_empty_block and lb_publish_empty charge and publish the shortcut. lb_block_margin_trim_resolve(tag, row, edit state, edit edges) queries a tree one node at a time and returns an ordered LbTrimEdge span or refusal. See geometry/README.md. |
| flow | flow, tests/features/block_justify, tests/measured_leaves | geometry, API leaf | lb_requests_alignment, lb_block_justify, lb_positioned_justify, lb_child_new and lb_child_step(edit child, edit frame, ctx) to LaStepResult. Child owns retries and export cursor. |
| position | positioned, position, tests/static_position_law, tests/flow_and_position | geometry, flow | lb_positioned_box_new and lb_positioned_box_new_with_clearance build checked LbPositionedBox. lb_positioned_box_step returns LbPositionedStep. lb_position_step and lb_publish drain extras into the frame draft. |
| shaping | shaper, shaper/tests, inline_cache, tests/prepared_cache | API shaping and text/engine preparation | lb_batch_shaper_configure, lb_batch_shaper_batch, lb_batch_shaper_deliver, lb_preparation_reply_receive, lb_cache_get/insert/close and lb_mix_text_node. Input LbPreparedCacheKey, value a retained TePreparedCore. |
| lines | line_output, tests/column_edits, tests/column_fresh, tests/column_work, tests/fragmentation | geometry, API line store, text/engine paint | lb_shifts_advance, lb_line_output_new/step consume TeLine. lb_pending_push/shift_one/publish/retire. Supply lb_line_boxes, lb_line_inline_extents, lb_cut_lines, lb_cut_lines_with_baselines for columns. |
| inline | inline, lookahead, place_seed, tests/inline_edits, tests/inline_repairs, tests/block_and_ifc | flow, geometry, shaping, lines | lb_inline_follows(edit frame, ctx) yields absent while scanning. lb_paragraph and lb_clamped_paragraph install LbParagraph. lb_paragraph_step(edit paragraph, edit frame, ctx, edit budget) to LbInlineStep. |
| alignment | content_alignment, overflow_seed, tests/scroll_containers | lines, geometry, API scroll | lb_alignment_new, lb_alignment_begin and lb_alignment_step(edit alignment, edit frame) advance one translation at a time. Preserve seed counters. |
| reuse | resume, simple_inline, simple_inline/patch, tests/wave8, tests/end_to_end_reuse_and_receipts | geometry, position, API graph and observe | lb_try_resume, lb_step_resume, lb_resume_receive to LbResumeStep. lb_try_answer_cold_block and lb_try_patch_prev_block return optional retained answers. Miss leaves old root intact. |
| frame | lib, tests/common/mod, tests/common/policies, tests/common/uncached, tests/tree_stores, tests/work_bounds | preceding groups, API jobs | lb_register_block, factories and lb_block_frame_* over LbBlockFrame. lb_measured_step(edit frame, ctx, edit budget) to LaStepResult. Own frame helper implementations and integration of phase actions. |
| controls | button, button_scope, clamp, tests/features/button_content, tests/features/line_clamp, tests/features/main | frame, geometry | lb_configure_button_content, lb_button_fits, lb_check_button_contents, lb_button_frame_new/step, lb_clamp_frame_new/with_line_limit/step. Supply checked LbClampSizes job map. |
| products | examples/block_and_flex, examples/block_only, examples/block_without_inline, examples/common/mod, examples/full_layout, examples/text_only, examples/with_columns, tests/paid_by_use, tests/grid_contributions, tests/grid_fit_content, tests/features/named_grid_lines, tests/wrapped_flex | frame, controls, external solver registrations | Build the six registry variants and verify refusal, link reachability and solver crossings. K composition only, Rust fixtures unchanged. |
| bounds | tests/bounded_runs, tests/bounded_runs/calibration, tests/bounded_runs/checks, tests/bounded_runs/endings, tests/bounded_runs/trees | frame, controls, release queue | Replay every checkpoint, construction, cancel, ticket and drop trace. Host supplies readings. Keep the original calibration, costs and negative seeds. |

The finished bands implementation stays under bands/ and links first
inside the lead's geometry assignment. Its root adapter and tests retain
the same paths. Put geometry and margin trim services under geometry/.
Reference the two input lists in this order when using the lead group.

Publish frame primitives (borrowed walks, placement, base queries and hold
operations) before linking their consumers. Then link frame dispatch after
the phase routines. Likewise split geometry's leaf transforms from vertical
finalization. Break service cycles by returning actions to the frame loop.
Never reenter an active loan. Extensions belong to the row defining them.

## Values and state transitions

* A row index, count or byte offset is u32, a byte total or revision u64.
  Session row 0 is valid. Reserve 0xffffffff for absent local row handles,
  never for external values. Store optional unrestricted IDs and units in
  La optional rows. Every table is typed by the field's domain. For example
  space indexes LaConstraintSpace, metrics indexes LbMetrics and rects
  selects an ordered exclusion collection. Node and generation are the two
  LaNodeKey words. Check generation on resumption. Use 0/1 for flags, TRBL
  for physical sides and inline then block for logical pairs. Layout units
  are i32 in 1/64 px, saturating per operation. The cursor is an i64 sum.
  Preserve raw float payloads, validate UTF-8 on entry and use half-open ranges.
* Tags follow Rust declaration order from zero. Question is Layout, Measure,
  Intrinsic. Phase is Init, Resume, ResumeAnswer, Children, MaxMeasure,
  NaturalWidth, Inline, Flow, Intrinsic(node), AlignContent, Position,
  Publish, Release. FlowChild is Box(node), Text(node), Advanced, End.
  LbBlockRule.place is active only for Place. LbFramePolicy.inline_mode
  selects off, paragraph, clamped. Keep omitted rules debug-only.
* Child stage is Clear, Intrinsic, Band, Layout, Receive, Export. LbJustify
  is Start, Center, End. Alignment divisor zero means inactive. Clear mask
  bit zero means left, bit one right. Position stage is Start, Shrink, Place.
  PositionedStep is Ask(question) or Place(fragment,x,y). ResumeStep is
  Continue, Ask(question), Done(children,height,baselines), Abort, Error(diagnostic).
  InlineStep is Work(LaStepResult) or Done. Button pass is Measure(available)
  or Final. Clamp pass is Natural, Searching, Ellipsis, Clamped(path).
* Bands use La float tags (Left 1) and direction (Ltr 0, Rtl 1). Pack left
  high, right low. Edges use MIN and MAX respectively for missing sides.
  Free returns a single pair even for inverted bounds. Missing next bottom
  is 2147483648. Invalid area is a successful no-op. Allocation refusal
  returns false and leaves the prior index queryable. LbBandRequest selects
  shape-aware policy separately from the rectangular index.

## Who publishes and releases

1. A layout job owns the session, tree snapshot, graph, budget and registered
   frame slots. Each frame owns one draft and exclusively lends it to one
   phase at a time. Charge attempted work before advancing the checkpoint.
   A yield preserves progress and remaining credit. Validate session, node,
   epoch, run and generation before consuming a child or shape reply once.
   No borrowed slice survives suspension. Trap discards unpublished work
   with unknown charge. Refusal and cancellation leave the accepted root live.
2. Frame extras own walk stacks, temporary child holds, dirty exclusions,
   positioned and bubble queues, alignment, scroll and resume slots. Child
   and paragraph each own their own band index. Stage lists and references
   before publishing the fragment. Transfer exactly one answer hold to jobs.
   Only the API job accepts a new root. On stop, hand unconsumed refs, lines
   and drafts to arena retirement, release root and owned exclusions once,
   then clear the slot. Preserve policy across recycle. See
   [LLP 0035](../../../../llp/0035-exact3-release-port.research.md#layout-lifetime-graph).
3. Paragraph owns stack, text, styles, atomics, deferred floats, prepared
   hold, paint and replay cursors. Shaper owns posted inputs and pending
   replies. Cancel invalidates tickets and retires unused results. Cache
   owns one hold per admitted core until eviction or close. Lookup acquires
   a separate hold. Pending lines own chunks through hash, gather and lookup,
   then transfer the interned ID. Drop retires unpublished chunks. Line cuts
   are independent copies. Position and reuse borrow graph data until an
   answer takes its own hold. Failed speculation releases its private holds.
4. The wrapper owns its inner frame, measurement answers and search storage.
   Clamp sizes belong to one job. Remove installed path entries on every
   exit including cancellation. Button validation precedes the final offer.
   Trim and pure geometry return caller-owned values. No process-global state.
