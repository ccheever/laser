# Grid integration

The initial published assignments apply. Geometry and place belong to
the lead. Tracks and sizing have active writers. Position remains its
own group. See PLAN.md for the shared layout and call conventions.

Each group should put a file named `SOURCES` beside its check.sh. List
production K paths relative to your directory in dependency order, one per
line. Omit tests, standalone owners, fixtures, shared.lsrk and vendor code.
Until the list lands the combined check uses your top-level *.lsrk files.
Stage shared.lsrk as a sibling to import records. Keep group-specific
questions under `## For the lead` in your NOTES.md.

## place

The lead will integrate gd_auto_repeat_count for the names group's repeated_lines
integration. The four fixed widths 0, 104, 105 and 145 px exercise counts
1, 1, 2 and 3 before collapse.

## Geometry calls

The lead supplies the following in the production join. Units are raw i32.

* gd_as_self(value), gd_justify_content(value), gd_align_content(value)
  take u32 tags. GD_CONTENT_* gives the seven result tags in PLAN order.
* gd_resolve_alignment(value: LaGridAlignment, fallback, axis: u32,
  parent, child: LaWriting) and gd_item_alignment(parent, child: LaBoxStyle,
  axis: u32) return GdAlignment.
* gd_logical_edges(writing: LaWriting, axis: u32) returns LaIndexPair of
  TRBL indices for any element type. gd_logical_sides(writing:, s:, axis:)
  selects both units into LaUnitPair. gd_sides(top:, right:, bottom:, left:)
  makes LaLayoutSides.
* gd_logical_size(writing:, size:) maps LaLayoutSize to LaUnitPair.
  gd_physical_size(writing:, size:) maps the other way.
  gd_physical_offset(writing:, parent:, child:, inline_pos:, block_pos:)
  takes two LaUnitPair sizes and two i64 offsets and returns LaLayoutPoint.
* gd_border_box(size: LaLayoutSize) and gd_union(a, b: LaLayoutRect,
  offset: LaLayoutPoint) return LaLayoutRect.
* gd_item_geometry_offset(item: GdItemGeometry, axis: u32, child_size: i32)
  returns i64. gd_item_geometry_baseline(item:, parent:, child:, axis:,
  size:, lines:) takes the child writing from its borrowed space. Its u64
  result has raw i32 in the low word, presence at bit 32 and last at bit 33.

The geometry group now provides gd_box_edges(writing:, border:, padding:)
on resolved sides, gd_non_scrolling_overflow(s: LaBoxStyle),
gd_row_dependent_ratio(s: LaBoxStyle), gd_cyclic_baseline on the three
height lengths with a size/min/max reads_basis mask and
gd_apply_container_inline_keywords. The clamp and fit functions take
LaResolvedLength replies until the API length resolver lands. The caller
propagates padding failures before asking either function for a decision.

## Merge a4758abd

No new grid group directories or requests landed. Vendor now has the
updated API shared file, the lengths group's percentage.lsrk and unit
types.lsrk, lib.lsrk and distribution.lsrk in order. The last unit file
uses Arena. Omit it for standalone geometry on Wasm. Include it for the
full native join. I renamed geometry's gd_keyword to gd_intrinsic_value
after the join caught a conflict with the identifier parser.

Box callers can reserve six La table slots with gd_box_slots. Pass resolved
padding, padding-edge border, gutters and trimmed margins to
gd_box_geometry_new. Pref/min/max calculation replies are read only for
Calc. gd_box_intrinsic_space maps an intrinsic question before that call.
Use gd_item_slot for a reserved space. gd_item_geometry_new takes the
two GdArea values, two GdAlignment values, resolved TRBL margins and a
padding status with the edges. It installs the child space and item only
on success. All three sizing entries return LaResolvedLength with the
layout API's diagnostic tags. See geometry/oracle/boundary.lsrk for calls.
