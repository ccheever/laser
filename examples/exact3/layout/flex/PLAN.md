# Flex handoff at fa6a2bcc

The lead owns the crate root, shared schema, vendor snapshots, combined
adapter, coverage and evidence. Each writer owns only its named directory
including tests, adapter fragments, notes and proposed coverage rows.
Use the pinned Rust files without editing them. A missing service may have
a small local K stand-in for standalone tests. Identify it in the group's
research and exclude it from the integrated link. No second types file.

## Frozen interface

`shared.lsrk` v1 SHA-256
`04a7aead15ac206861c8bc352bba5c153bf6e5a1ef058442467da14e65c40885`
is the only source of flex exchange records and tagged unions. It has no
functions. Stage shared.lsrk unchanged as a sibling for native consumers.
Use direct imports such as `from "shared.lsrk" import FxTarget, FxResolution`
and omit --target. The native build and three-arm tests can import all
30 records, including all 287 fields. See [the probe](oracle/schema.py).
Keep a record and its operations in the consumer if its callers use scalars
or slices. Join a producer with any caller passing, editing or returning
a record across the call. Join nested La types, owners and their callers.
Explicit targets, including Wasm, require a standalone source. The root
checks both an imported native build and the joined targets.

Distribution calls base_round. For native imports append the unchanged
vendor/base/libm/integral.lsrk to core/distribution.lsrk before staging
that consumer beside shared.lsrk. A cross-module call to the math
function blocks certify no_alloc on 378c10b8. Retain both annotations.
For a joined build the vendor list includes integral.lsrk once.

Include each dependency once, in order

1. vendor/base/libm/integral.lsrk, vendor/layout/api/shared.lsrk, vendor/layout/unit/{types,lib,distribution}.lsrk
   as needed, then API core in its PLAN order and required API or block services.
   Omit unused functions. Use the latest base snapshot named in vendor/SNAPSHOT.
2. shared.lsrk once, then groups in the table order. Strip only imports
   satisfied by the join. Keep private helper types local. Stage separate
   owner entry points independently. No process-global stores.
3. The chosen test or adapter exports. Compare replay and adapter behavior
   before replacing a stand-in.

The combined driver reads GROUPS.tsv in order. In each group put one
relative production filename per line in SOURCES, in dependency order.
A target-specific SOURCES.wasm32 or SOURCES.native64 takes precedence.
Without a manifest the driver uses sorted K files outside oracle, tests,
fixtures and vendor, omitting test and bench modules. Exclude stand-ins
from the production list. Only list files inside your own group.

Use Fx types, fx_ functions, FX_ constants, test_fx_ tests. Unless named
below, use fx_module_function or fx_receiver_method in snake case with Rust
parameter order, edit for mutable arguments, La values by value, borrowed
slices for contiguous sequences, typed arenas for growable storage. Use
LaStepResult (including LaRefusal) at the frame boundary. Propagate unit
diagnostics separately from optional results. Empty, decline, refusal and
yield are different outcomes.

## One writer per group

[GROUPS.tsv](GROUPS.tsv) gives the full paths for the coordinator. Each
row can start standalone differential work. The needs column orders the
local groups for integration. Upstream prerequisites are in the table
below. See [lead notes](LEAD-NOTES.md) for the core that has landed.

The lead completed geometry, alignment and distribution in core. Geometry is the common prerequisite for item, fast, measure,
layout and support. Layout owns resume and frame owns the edge fixtures.
All nine groups can start from this frozen interface.

Paths under layout/flex/src omit .rs. Outside src the path starts with tests
or examples. This is integration order. Groups can start differential work
independently against recorded inputs. API prerequisites follow layout/api/PLAN.md.

| Writer | Rust files | Needs | K interface |
|---|---|---|---|
| core (done) | alignment, distribution, geometry | unit, API lengths and ratio | fx_justify, fx_lines, fx_cross_packing(keyword, reverse) return packing u32. fx_before(pack, index, count, free), fx_share_prefix(free, index, count, reverse), fx_cross_offset(alignment, reverse, free) return i64. fx_static_alignment(pack, flex_reverse, reverse) returns La tag. fx_factor(v f32) returns f64. fx_target(base, low, high, grow, shrink) takes raw i32 and two u32 words. fx_hypothetical(t), fx_next(edit shares, weight, through), fx_start(capacity, growing), fx_run(edit s, edit rows, credit, edit progress) use FxTarget, FxShares, FxResolution, Slice[FxTarget] and FxProgress. fx_unit, fx_physical, fx_axis_sides, fx_dimensions, fx_physical_size, fx_align, fx_cross_alignment(parent, item, cross) returning FxAlignment, fx_solver. FxBoxMetrics and FxContainer constructors, clamp, transfer, basis, point and sides. FxSourceOrder push_back/relocate/pop_front. |
| item | item, item_tests | core, API lengths, tree, graph | fx_intrinsic_input and FxItem new, supply_content, target, fit/content/layout questions, read_content, stretch and baseline operations. fx_child_answer, natural height/width checks, fragment matches and overflow tests. |
| fast | fast_path, tests/fast_path_equal.rs | core, item | fx_in_flow, FxAdmission new/item/finish, FxBases add/exit, FxStack new/step over FxTarget rows. fx_diagnose_fast_path_exit(tree, node, space) returns FxExit. Supply property text lookup. Test patch and custom-solver cases again when linked. |
| measure | intrinsic, tests/support/questions.rs | core, item, fast | fx_intrinsic_new(node, input, ctx, children) and fx_intrinsic_step(edit state, ctx) return initialized FxIntrinsic or diagnostic and LaStepResult respectively. |
| layout | resume, layout, layout/cold, tests/support/captures.rs | core, item, fast, measure, API jobs, lists, observe, graph, views, block positioned | fx_column, fx_resume_item, fx_contained, FxResume new/check/place/finish. FxResumeResult status 0 restart, 1 more, 2 completed. Check appends keys to FxSourceOrder. FxLayout new_with_scratch, step(edit layout, edit ctx, parent, edit budget, limit), take_scratch, release. Own both sides of hot/cold transitions including restart and positioning. Return LaStepResult. |
| support | simple_inline/support, simple_inline/abs | core, API leaf, tree, graph | FxSimpleItem, FxSimpleLine, FxContainerMetrics, FxPrebuilt set/take/release. fx_resolve_line_flex, fx_validate_flex_children, fx_measure_leaf_cross, fx_child_layout_space, fx_simple_max_content_width, fx_place_simple_abs_children, fx_solve_abs_only_flex. Keep mutually dependent subtree checks together. |
| patch | simple_inline/patch | support, API observe, lists, txn | fx_resolve_flex_child_container, fx_flex_prev_keep_serial, fx_record_flex_child_obs, fx_try_patch_prev_flex returning FxColdResult. Own row wrap and column patch drafts. |
| simple | simple_inline | core, support, patch, API jobs | fx_try_answer_simple_flex(kind, ctx, edit cold, edit budget) and fx_solve_child_container. Drive FxChildRequest from support or patch via bounded child stack. Return FxColdResult. |
| frame | lib, tests/flex_parity.rs, tests/support/mod.rs, examples/share_edges.rs, tests/share_edges.rs | layout, measure, simple | FxFrame construction, factory variants, registration, step, pool and cold hooks in README. Exercise complete trees, receipts, cancellation and repeated polls. fx_edges_differing(table UTF-8), fx_edges_moved, fx_edges_main. Run both factories on 577 lines and the altered row, including Wasm. |

## Representations

Use i32 raw 1/64 px, i64 sums, u32 indices/counts, u64 byte totals. Ranges
are half open. Node u64 has index low and generation high. Other IDs select
slots in the issuing frame's typed tables. Zero is a legal ID. Slots for
padding, border and margin hold LaLayoutSides in TRBL order, paired metrics
hold LaUnitPair or paired LaOptionalUnit, writing and ratio select LaWriting
and LaAspectRatio. Copying a slot never retains it. Check generation before
resuming. Mask bits 0/1 mean inline/block, margin bits 0..3 mean TRBL.
Presence fields are 0 or 1. SimpleItem OptU uses i32::MIN only for absence.
Float fields are IEEE words (grow and shrink binary32, sums and prefixes
binary64). Interpret them in K only when needed.

Use La constants for style, alignment, solver and diagnostics. Flex enumerations
follow Rust declaration order from zero, including State, Phase and SubtreeCheck.
Use phase payload flag for bool, offer for U, available for Available.
Packing tags Start, End, Center, Between, Around, Evenly are 0..5 with bit 3
for reversal on tags 2..5. FxExit diagnostic wins, property 0 means admitted.
Property IDs 1..16 are SIZE, MIN, MAX, GAP, MARGIN, PADDING in Rust table
order, followed by flex-wrap, align-content, order, align-items, align-self,
aspect-ratio, flex-basis, flex-grow, flex-shrink. FxColdResult tags are
0 decline, 1 answer, 2 refusal, 3 child request. FxSubtree height is active
only for Yes. Keep the simple flag bit order in support.rs.

## Ownership and refusal

* The API job owns the tree, calculation table, graph, child lists, observed
  runs, shared budget and published root. FxFrame owns one initial question
  and transfers its scratch to layout or initializes intrinsic. Pool only
  cleared item and target capacity up to 64 with no holds. Whole row variants
  disable keep and resume. The frame charges initialization once, then the
  active driver charges before work, up to 64 steps including initialization.
* FxLayout owns source and stable order queues, geometry, items, targets,
  lines, cursors, admission, out-of-flow queues, pending questions, position,
  bounds and baselines. Take final holds exactly once for placement or retire
  them via the arena on drop. Keep an independent completed list only after
  success. Resume owns a private list draft and checked rows. Restart discards
  it. Intrinsic owns sums and any unanswered item. Neither retains a loan
  through suspension.
* A line lends its rows to core with late minima installed before the first
  visit. FxResolution holds the next physical index (count at a boundary),
  phase 0 initial, 1 weights, 2 shares, 3 freeze, 4 done. fx_run reports 0
  invalid, 1 paused, 2 complete, 3 overflow. Pay progress.paid once from
  offered credit including the failing attempt. For a precharged step use
  credit 1 and no second debit. Never publish partial sizes. On cancellation
  discard the line. Retry starts from fresh inputs.
* Cold work marks observations before speculation. Support owns prebuilt
  holds until transfer. Simple saves and restores prior context across child
  dispatch. Patch stages COW list edits and serials. On decline, cancellation
  or refusal unwind drafts, release remaining holds and restore observations.
  One success transfers one root hold to the job. A trap discards the
  unpublished operation with charge unknown. Preserve prior publication.
