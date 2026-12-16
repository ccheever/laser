# exact-layout tree interface

This is the contract for the tree group. The implementation and evidence status for
each file is in coverage.csv. The names follow the lead's index. Trait calls on
SimpleTree specialize to the corresponding concrete operation.

| State | Owner and lifetime |
|---|---|
| Node slots, generations, free stack, child order, refusal words, ancestor counts | LaSimpleTree allocates in session storage. Only live generation matches may be read. Anonymous keys borrow the owner. |
| Immutable style, tracks, columns, text and optional leaf handles | Tree installs values and publishes projections. The lengths group supplies expression and property services. Leaf owns measurement calls. |
| Turn, natural generation, source identity and text versions | Tree advances counters. A new session gets a distinct source identity. Restoring fields restores their version and leaves the counters advanced. |
| Removal journal | Tree records removed keys after subscription. Jobs drains in order. |
| Cursor and text checkpoint | Caller owns one walk. A measured walk needs no text checkpoint. |
| Field snapshots, removed slots, bitmap and ancestor undo | Tree transfers snapshots to txn, which returns them in reverse on rollback or retires on commit. Tree charges each resumed walk. |
| State dump | Caller owns the output buffer. Tree emits fields in slot order and excludes the turn. |

## Checking the port

Run `./check.sh` from this directory with the environment below.
Use `./check.sh build` for just the two Lean gates and release builds,
`./check.sh bench` for the paired scan samples and
`./oracle/audit.sh tree.lsrk` for a separate sweep of that file.
Supply only changed implementation files. The audit runs kmutate
with seed 5, at most 40 faults and two jobs. It first compiles only the
K declarations used by the selected tests, including any harvested
vectors they read. A passing copy then runs the full fixed-vector
replay and limits cases. Both stages must pass on the unchanged copy.

Before adding follow-up tests, collect a run with
`python3 -B oracle/receipts.py collect "$CARGO_TARGET_DIR/tree-audit" tree.lsrk`.
Use a fresh output directory for each run. Keep the resulting receipt.json
outside the checkout. The combine command accepts those JSON paths
and writes oracle/audit.tsv and oracle/audit-inputs.json. Each row
records the original verdict. The check verifies the file hashes and
reconstructs the mutant from its actual replacement line. It counts
a cached refusal only with matching compiler pin, scripts, Rust answers,
shared and vendored K, and the same executable K input. Any changed
full suite invalidates a full-stage result. The focused stage checks the
hash of its own complete joined declarations, including test bodies.
The old pin-only records in oracle/audit-legacy.tsv remain historical.
Each survivor needs a replayed witness in oracle/receipts.py or a reason
in mutation-survivors.tsv. The main gate always regenerates Rust observations and compares
them with the committed vectors. It writes answers.txt, reach.tsv and
evidence.json under `$CARGO_TARGET_DIR/layout-tree`. Compare these outputs
with the committed copies before publishing a refresh. The lead runs in
a disposable copy without evidence.json and gets a fresh file there too.

For an additional host-side cursor comparison after either build,
keep the same CARGO_TARGET_DIR and set RUST_TREE. Run
`python3 -B oracle/frames.py` from this directory. The probe includes
the original children.rs and the projected cursor in separate modules
so it can seed the private index on both. It checks out-of-range reads
on a small tree. The K replay independently supplies successful reads
at the same positions and checks the resulting absolute ordinals.

Set LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR and
K_PIN as in the pinned compiler environment. The build mode needs no
Rust checkout. For the full run set EXACT3_PIN, RUSTUP_TOOLCHAIN and
RUST_TREE to the reference pin, its toolchain and its source directory.
Use Python 3.9 or later, Node, Clang with wasm32 support and llvm-ar
on PATH. Cargo runs offline with the lock file. The check uses the
parent API scripts and joins core and
lengths first. Tests also use leaf/table.lsrk and the graph and transaction
services required for journal checks. The standalone
build checks the text, table and math files against the newest
published base snapshot. The legacy vendor/base/002 path now holds
snapshot 007 for consumers that reference this path directly. The
combined build gets its text module from text/SOURCES. A detached
API copy needs BASE_SNAPSHOTS pointing to the snapshot directory.
Only Cargo builds linked with a separate rustc disable thin LTO.

## Ownership at the Rust boundary

Production K in SOURCES allocates slots, immutable style and text blocks,
child arrays and undo holds inside caller-supplied memory. It computes
dependency counts once per shared style. Leaf objects remain opaque and
the leaf service owns the source table. Transactions own the order in
which snapshots are returned. The tree alone reverses the slot edits
and charges ancestor repair. See NOTES.md for buffer and retry contracts.

The group stages tree, styles, leaves, fields, paged_tree and
calculations as unchanged shared sibling modules. It joins the shared
calculation evaluator, paged text, journal, ancestor and debug helpers
with the tree implementation. See oracle/run_tree.py for the exact
inputs and the node journal member path adjustment. In the linked
job the K slot module issues keys, owns free links and transfers removed
rows. K retains and exchanges the immutable fields. The job carries
their block IDs. On write, the adapter preserves a displaced typed view
only if K reports another hold. The provider lends source views by
undo ordinal. K chooses whether to retain one, transfer it back or
retire it. The stock leaf table lends get and set operations.

LaFieldSave owns the two epochs, paragraph limit, refusal handle,
leaf state and style holds. LaRemovedSave owns the row, original
position, parent epoch and orphan progress. The linked adapter lends
one child at a time. Commit releases the removed row's style blocks.
Rollback returns its scalar fields and moves the typed views back.
The parent uses the reference loops at the end of undo.lsrk to check
the shared child operation. The module build links the implementation
in journal.lsrk in their place. See NOTES.md for the two call forms.

For raw and nested BoxChildren walks, la_tree_frame_open converts the
absolute u64 position to one relative edge. Pass the eight-word loan to
la_box_children_request and la_box_children_step. la_tree_frame_finish
returns the next absolute index and any pushed frame. The initial text
position is u64::MAX. An inline measured cursor uses Rust's u32::MAX
end marker. The compact API remains available for packed sibling slices.

K selects the display and writing of an anonymous style. The typed
job caches the result, assembles BoxStyle and TextStyle and runs parts of the high-level insertion, mutation,
classification and removal bodies. The linked calculation table keeps seven u32 words
per live expression. A Rust reference view is populated from the K
read operation. Pop removes one row per transaction charge. Each slot
loan has a 24-word header and one 56-word row. Text storage and scan
offsets use u64. K writes every page into the transferred allocation,
retains the page ticket on capture and scans at most 16 KiB per poll.

The transaction ABI carries a 16-word field hold and twelve more
words for the shared journal ticket, leaf save and reference count.
Rollback validates depth before exchange. A 32-word continuation
retains the dependency or keyword proof and the next absolute key.
The host supplies the matching typed row each time.

For state_text, use la_tree_state_step with a two-word zeroed cursor
and at least 80 scratch bytes. Append the indicated prefix, then supply
the requested field before stepping again. la_tree_state_value formats
keys, lists, epochs, limits and optional leaf pointers. For lists pass
first=true only for item zero, then present=false for the terminator.
An empty list needs one call with first=true and present=false.
la_tree_state_nested uses a 320-byte buffer for dependencies, keyword
counts and refusals. The formatter accepts extra room for long names. la_tree_state_string accepts whole UTF-8
pages. The Unicode escape property comes from oracle/escape_table.rs
and is committed in state.lsrk. The limits gate regenerates it with the pinned Rust compiler and checks exact equality. For actions 14 and 15, pass a zeroed two-word
cursor and the style image to la_tree_style_field with at least 640
scratch bytes. The second word gives the emitted length. A zero length
requests the current nested value in the context loan. Rust supplies
that one Debug value. The shared writer advances the cursor after
successful output. The packed same-session comparator is a separate API.

## What the tests compare

The release driver keeps the original test bodies. A separate native
link compares a public trace byte for byte with the stock crate before
enabling early returns in the generated bindings. It skips every K
entry together and each discovered adapter call separately. It also
compares ten panic payloads with the reference. The journal trace
checks commit and rollback with 0, 1, 63, 64, 65 and 129 children.
Additional controls replace selected successful binding outputs. A surviving trace or
an uncalled entry fails the gate. The stock suites use bindings without these hooks.

A separate diagnostic build exports a driver for every case from both
K suites. It records function entry in a copy of the generated native C
and checks every answer again. A missing entry from the group build or the three K files in
oracle/adapter fails the gate. This measures direct K replay. The adapter bypass controls
separately establish which K entries the Rust driver uses.

The method probe separately arms a named K entry for each LayoutTree
and TreeMutations method. The probe must fail if the expected entry is
skipped during that one invocation. A rollback comparison replays a
63-edge chain under one credit per poll. The bitmap comparison wraps
the pinned Rust planner in its own module and compares pending edits,
each budgeted poll and the resulting words over 500,000 seeded inputs,
24 edge cases and 52 production-path appends. The Unicode test compares upper and lower
case mappings and string escaping for every scalar against the pinned Rust standard library.

The seeded text generator covers all six white-space rules, controls,
multibyte scalars, empty text, part boundaries, truncation and invalid
UTF-8. It compares readback, visibility, suspension and unsupported
writing-mode refusals with Rust. Invalid bytes must fail validation
without changing the slot. The generator reports the first difference.
Lengths compare the NaN diagnostic by class. Non-NaN numeric outputs
use exact raw values. Signed zeros are preserved as input bits.
The adapter uses neither serde derives nor platform math.

## Interface index

### src/style.rs · tree

| Rust item and public members | K interface |
|---|---|
| `AlignContent { Normal, Stretch, Start, End, FlexStart, FlexEnd, Center, SpaceBetween, SpaceAround, SpaceEvenly, Baseline, LastBaseline }` | `u32 LA_ALIGN_CONTENT_…` |
| `AlignItems { Normal, Stretch, Start, End, FlexStart, FlexEnd, Center, Baseline, LastBaseline }` | `u32 LA_ALIGN_ITEMS_…` |
| `AlignSelf { Auto, Normal, Stretch, Start, End, FlexStart, FlexEnd, Center, Baseline, LastBaseline }` | `u32 LA_ALIGN_SELF_…` |
| `BoxSizing { ContentBox, BorderBox }` | `u32 LA_BOX_SIZING_…` |
| `ClearSide { None, Left, Right, Both, InlineStart, InlineEnd }` | `u32 LA_CLEAR_SIDE_…` |
| `Display { Inline, None, Block, FlowRoot, InlineBlock, Flex, InlineFlex, Grid, InlineGrid, GridLanes, InlineGridLanes, Table, TableRow, TableCell, Contents }` | `u32 LA_DISPLAY_…` |
| `FlexDirection { Row, RowReverse, Column, ColumnReverse }` | `u32 LA_FLEX_DIRECTION_…` |
| `FlexWrap { Nowrap, Wrap, WrapReverse }` | `u32 LA_FLEX_WRAP_…` |
| `FloatSide { None, Left, Right, InlineStart, InlineEnd }` | `u32 LA_FLOAT_SIDE_…` |
| `JustifyContent { Normal, FlexStart, FlexEnd, Start, End, Center, SpaceBetween, SpaceAround, SpaceEvenly, Stretch }` | `u32 LA_JUSTIFY_CONTENT_…` |
| `LineBreak { Auto, Loose, Normal, Strict, Anywhere }` | `u32 LA_LINE_BREAK_…` |
| `Overflow { Visible, Hidden, Clip, Scroll, Auto }` | `u32 LA_OVERFLOW_…` |
| `OverflowWrap { Normal, BreakWord, Anywhere }` | `u32 LA_OVERFLOW_WRAP_…` |
| `Position { Static, Relative, Absolute, Fixed, Sticky }` | `u32 LA_POSITION_…` |
| `TextAlign { Start, End, Left, Right, Center, Justify }` | `u32 LA_TEXT_ALIGN_…` |
| `TextWrap { Wrap, Nowrap, Balance }` | `u32 LA_TEXT_WRAP_…` |
| `UnicodeBidi { Normal, Embed, Isolate, BidiOverride, IsolateOverride, Plaintext }` | `u32 LA_UNICODE_BIDI_…` |
| `WhiteSpace { Normal, Nowrap, Pre, PreWrap, PreLine, BreakSpaces }` | `u32 LA_WHITE_SPACE_…` |
| `WordBreak { Normal, BreakAll, KeepAll, BreakWord }` | `u32 LA_WORD_BREAK_…` |
| `Display::is_grid_lanes` | `la_display_is_grid_lanes` |
| `Display::is_grid_like` | `la_display_is_grid_like` |
| `CalcId { 0 }` | `u32` |
| `LengthValue { Auto, Px, Percent, AuthoredPercent, Calc, Keyword }` | `LaLengthValue with LA_LENGTH_VALUE_…` |
| `LengthValue::is_percentage` | `la_length_value_is_percentage` |
| `LengthValue::is_zero_px` | `la_length_value_is_zero_px` |
| `LengthValue::is_nonneg_finite_px` | `la_length_value_is_nonneg_finite_px` |
| `LengthValue::is_non_basis` | `la_length_value_is_non_basis` |
| `LengthValue::is_intrinsic_keyword` | `la_length_value_is_intrinsic_keyword` |
| `LengthValue::intrinsic_keyword` | `la_length_value_intrinsic_keyword` |
| `LengthValue::is_stretch` | `la_length_value_is_stretch` |
| `LengthValue::is_auto_or_intrinsic` | `la_length_value_is_auto_or_intrinsic` |
| `LengthValue::reads_basis` | `la_length_value_reads_basis` |
| `LengthValue::is_percentage_in` | `la_length_value_is_percentage_in` |
| `VerticalAlign { Baseline, Sub, Super, Top, TextTop, Middle, Bottom, TextBottom, Length }` | `LaVerticalAlign with LA_VERTICAL_ALIGN_…` |
| `CalcExpression { px, fraction, percent }` | `LaCalcExpression` |
| `CalcExpression::at` | `la_calc_expression_at` |
| `CalcExpression::reads_basis` | `la_calc_expression_reads_basis` |
| `CalcTable` | `LaCalcTable` |
| `CalcTable::insert` | `la_calc_table_insert` and `la_tree_calculation` |
| `CalcTable::get` | `la_calc_table_get` and `la_tree_calc_read` |
| `CalcTable::resolve` | `la_calc_table_resolve` and `la_tree_calc_resolve` |
| `GridTrackSize { Auto, MinContent, MaxContent, Length, Fr, MinMax, FitContent, MinLength }` | `LaGridTrackSize with LA_GRID_TRACK_SIZE_…` |
| `GridStyle { columns, rows }` | `LaGridStyle` |
| `GridFlowAxis { Row, Column }` | `u32 LA_GRID_FLOW_AXIS_…` |
| `GridPacking { Sparse, Dense }` | `u32 LA_GRID_PACKING_…` |
| `GridAutoFlow { axis, packing }` | `LaGridAutoFlow` |
| `GridLine { Auto, Line, Span }` | `LaGridLine with LA_GRID_LINE_…` |
| `GridAlignment { Standard, Safe, SelfStart, SelfEnd, Left, Right }` | `LaGridAlignment with LA_GRID_ALIGNMENT_…` |
| `GridAlignment<Default>::default` | `la_grid_alignment_default` |
| `GridFlowTolerance { Normal, Length, Infinite }` | `LaGridFlowTolerance with LA_GRID_FLOW_TOLERANCE_…` |
| `GridContainerStyle { auto_flow, auto_tracks, auto_repeat, justify_items, align_items, flow_tolerance, track_limit }` | `LaGridContainerStyle` |
| `GridAutoRepeat { at, tracks, fit }` | `LaGridAutoRepeat` |
| `GridItemStyle { placement, justify_self, align_self }` | `LaGridItemStyle` |
| `IntrinsicSizeKeyword { MinContent, MaxContent, FitContent }` | `u32 LA_INTRINSIC_SIZE_KEYWORD_…` |
| `FlexItemKeywords` | `LaFlexItemKeywords` |
| `FlexItemKeywords::preferred` | `la_flex_item_keywords_preferred` |
| `FlexItemKeywords::set_preferred` | `la_flex_item_keywords_set_preferred` |
| `FlexItemKeywords::basis` | `la_flex_item_keywords_basis` |
| `FlexItemKeywords::set_basis` | `la_flex_item_keywords_set_basis` |
| `FlexOutset { by, fixed }` | `LaFlexOutset` |
| `BoxStyle { display, writing, box_sizing, leaf_sizing, position, hypothetical_inline, size, min_size, max_size, margin, trimmed_margins, padding, border, inset, float, clear, overflow, scrollbar_gutter, flex_direction, flex_wrap, flex_grow, flex_shrink, flex_basis, flex_outset, flex_item_keywords, justify_content, align_items, align_self, align_content, gap, columns, order, aspect_ratio, aspect_ratio_content_box, grid, grid_container, grid_item, absolute_clearance, inset_credit, resolved_deps }` | `LaBoxStyle` |
| `BoxStyle<Default>::default` | `la_box_style_default` |
| `ColumnFill { Auto, Balance }` | `u32 LA_COLUMN_FILL_…` |
| `ColumnStyle { count, width, gap, fill, spans_all, avoid_inside, breaks, clone_decorations }` | `LaColumnStyle` |
| `ColumnStyle::INITIAL` | `LA_COLUMN_STYLE_INITIAL` |
| `ColumnStyle<Default>::default` | `la_column_style_default` |
| `BoxStyle::column_style` | `la_box_style_column_style` |
| `BoxStyle::column_style_mut` | `la_box_style_column_style_mut` |
| `BoxStyle::establishes_columns` | `la_box_style_establishes_columns` |
| `BoxStyle::ratio_box_sizing` | `la_box_style_ratio_box_sizing` |
| `BoxStyle::dependencies` | `la_box_style_dependencies` |
| `FontStyle { font, size, weight, features }` | `LaFontStyle` |
| `FontStyle<Default>::default` | `la_font_style_default` |
| `TextStyle { font, lang, white_space, line_break, word_break, overflow_wrap, text_wrap, text_align, vertical_align, unicode_bidi, letter_spacing, word_spacing, line_height, properties, orphans, widows }` | `LaTextStyle` |
| `LineCount { 0 }` | `nonzero u8` |
| `LineCount<Default>::default` | `la_line_count_default` |
| `NodeInfo { style, children, deps, hints, epoch, style_epoch, has_text, has_leaf }` | `LaNodeInfo` |
| `LayoutTree` | `la_layout_tree_*` on the tree loans |
| `LayoutTree::retire_slot` | `la_layout_tree_retire_slot` |
| `LayoutTree::has_unread_keywords` | `la_layout_tree_has_unread_keywords` |
| `LayoutTree::contains` | `la_layout_tree_contains` |
| `LayoutTree::check_subtree` | `la_layout_tree_check_subtree` |
| `LayoutTree::has_leaf_storage` | `la_layout_tree_has_leaf_storage` |
| `LayoutTree::leaf_source` | `la_layout_tree_leaf_source` |
| `LayoutTree::mutations` | `la_layout_tree_mutations` |
| `LayoutTree::children` | `la_layout_tree_children` |
| `LayoutTree::parent` | `la_layout_tree_parent` |
| `LayoutTree::style` | `la_layout_tree_style` |
| `LayoutTree::has_measured_leaf` | `la_layout_tree_has_measured_leaf` |
| `LayoutTree::text_style` | `la_layout_tree_text_style` |
| `LayoutTree::text` | `la_layout_tree_text` |
| `LayoutTree::text_source` | `la_layout_tree_text_source` |
| `LayoutTree::paragraph_limit` | `la_layout_tree_paragraph_limit` |
| `LayoutTree::epoch` | `la_layout_tree_epoch` |
| `LayoutTree::style_epoch` | `la_layout_tree_style_epoch` |
| `LayoutTree::natural_gen` | `la_layout_tree_natural_gen` |
| `LayoutTree::deps` | `la_layout_tree_deps` |
| `LayoutTree::hints` | `la_layout_tree_hints` |
| `LayoutTree::calc_table` | `la_layout_tree_calc_table` |
| `LayoutTree::node_info` | `la_layout_tree_node_info` |
| `TextVersion { 0 }` | `LaTextVersion` |
| `TextSourceId` | Non-recycled u64 session identity |
| `TextSourceId<PartialEq>::eq` | Identity equality in `la_text_scan_step` |
| `rendered_text` | `la_rendered_text` |
| `TextScan` | Nine u64 checkpoint words |
| `TextScan::step` | `la_text_scan_step` |
| `SimpleTree { calc }` | `LaSimpleTree` identity with two u64 storage loans and `LaCalcTable` |
| `SimpleTree::turn` | `la_simple_tree_turn` |
| `SimpleTree::begin_turn` | `la_simple_tree_begin_turn` |
| `SimpleTree::touch_local` | `la_simple_tree_touch_local` |
| `SimpleTree::set_epoch` | `la_simple_tree_set_epoch` |
| `SimpleTree::contains` | `la_simple_tree_contains` |
| `SimpleTree::touch` | `la_simple_tree_touch` |
| `SimpleTree::insert` | `la_simple_tree_insert` |
| `SimpleTree::set_style` | `la_simple_tree_set_style` |
| `SimpleTree::set_paragraph_limit` | `la_simple_tree_set_paragraph_limit` |
| `SimpleTree::set_text` | `la_simple_tree_set_text` |
| `SimpleTree::set_text_style` | `la_simple_tree_set_text_style` |
| `SimpleTree::reparent` | `la_simple_tree_reparent` |
| `SimpleTree::remove` | `la_simple_tree_remove` |

### src/style/tree.rs · tree

| Rust item and public members | K interface |
|---|---|
| `SimpleTree<LayoutTree>::retire_slot` | `la_layout_tree_retire_slot` |
| `SimpleTree<LayoutTree>::has_unread_keywords` | `la_layout_tree_has_unread_keywords` |
| `SimpleTree<LayoutTree>::contains` | `la_layout_tree_contains` |
| `SimpleTree<LayoutTree>::check_subtree` | `la_layout_tree_check_subtree` |
| `SimpleTree<LayoutTree>::has_leaf_storage` | `la_layout_tree_has_leaf_storage` |
| `SimpleTree<LayoutTree>::leaf_source` | `la_layout_tree_leaf_source` |
| `SimpleTree<LayoutTree>::mutations` | `la_layout_tree_mutations` |
| `SimpleTree<LayoutTree>::has_measured_leaf` | `la_layout_tree_has_measured_leaf` |
| `SimpleTree<LayoutTree>::children` | `la_layout_tree_children` |
| `SimpleTree<LayoutTree>::parent` | `la_layout_tree_parent` |
| `SimpleTree<LayoutTree>::style` | `la_layout_tree_style` |
| `SimpleTree<LayoutTree>::text_style` | `la_layout_tree_text_style` |
| `SimpleTree<LayoutTree>::paragraph_limit` | `la_layout_tree_paragraph_limit` |
| `SimpleTree<LayoutTree>::text` | `la_layout_tree_text` |
| `SimpleTree<LayoutTree>::text_source` | `la_layout_tree_text_source` |
| `SimpleTree<LayoutTree>::epoch` | `la_layout_tree_epoch` |
| `SimpleTree<LayoutTree>::style_epoch` | `la_layout_tree_style_epoch` |
| `SimpleTree<LayoutTree>::natural_gen` | `la_layout_tree_natural_gen` |
| `SimpleTree<LayoutTree>::deps` | `la_layout_tree_deps` |
| `SimpleTree<LayoutTree>::hints` | `la_layout_tree_hints` |
| `SimpleTree<LayoutTree>::calc_table` | `la_layout_tree_calc_table` |
| `SimpleTree<LayoutTree>::node_info` | `la_layout_tree_node_info` |

### src/style/children.rs · tree

| Rust item and public members | K interface |
|---|---|
| `BoxChildren` | Mode, depth and three u32 words per frame |
| `BoxChildren::new` | `la_box_children_new` |
| `BoxChildren::measured` | `la_box_children_measured` |
| `BoxChildren::restarted` | `la_box_children_restarted` |
| `BoxChildren::has_raw_text` | `la_box_children_has_raw_text` |
| `BoxChildren::scan_text` | `la_box_children_scan_text` |
| `BoxChildren::step` | `la_box_children_step` |

### src/style/admission.rs · tree

| Rust item and public members | K interface |
|---|---|
| `BoxStyle::layout_refusal` | `la_box_style_layout_refusal` |

### src/style/order.rs · tree

| Rust item and public members | K interface |
|---|---|
| `SimpleTree::child_index` | `la_simple_tree_child_index` |

### src/style/state.rs · tree

| Rust item and public members | K interface |
|---|---|
| `SimpleTree::state_text` | `la_simple_tree_state_text` for field comparison and `la_tree_state_step` with `la_tree_state_value` for the Debug writer |

### src/style/undo.rs · tree

| Rust item and public members | K interface |
|---|---|
| `SimpleTree::insert_local` | `la_simple_tree_insert` with `local=true` |
| `SimpleTree::set_style_local` | `la_simple_tree_set_style` with `local=true` |
| `SimpleTree::set_text_style_local` | `la_simple_tree_set_text_style` with `local=true` |
| `SimpleTree::set_paragraph_limit_local` | `la_simple_tree_set_paragraph_limit` with `local=true` |
| `SimpleTree::set_text_local` | `la_simple_tree_set_text` with `local=true` |
| `SimpleTree::reparent_local` | `la_simple_tree_reparent` with `local=true` |
| `SimpleTree::remove_one_local` | `la_simple_tree_remove_one_local` |
| `NodeFieldsSnapshot` | `LaFieldSave` via `la_fields_capture` and `la_fields_restore` |
| `RemovedNode` | `LaRemovedSave` via `la_removed_bind`, `la_removed_child` and `la_removed_take` |

### src/job_tree.rs · tree

| Rust item and public members | K interface |
|---|---|
| `TreeMutations` | `la_tree_mutations_*` on the tree loans |
| `TreeMutations::removed_nodes` | `la_tree_mutations_removed_nodes` |
| `TreeMutations::begin_turn` | `la_tree_mutations_begin_turn` |
| `TreeMutations::turn` | `la_tree_mutations_turn` |
| `TreeMutations::touch_local` | `la_tree_mutations_touch_local` |
| `SimpleTree<TreeMutations>::removed_nodes` | `la_tree_mutations_removed_nodes` |
| `SimpleTree<TreeMutations>::begin_turn` | `la_tree_mutations_begin_turn` |
| `SimpleTree<TreeMutations>::turn` | `la_tree_mutations_turn` |
| `SimpleTree<TreeMutations>::touch_local` | `la_tree_mutations_touch_local` |

