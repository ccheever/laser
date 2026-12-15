# Layout views

The following interface follows [the join contract](../PLAN.md).
Run `./check.sh` with the environment from [PORTING.md](../../../PORTING.md).
`./check.sh bench` compares repeated optimized scrollport queries on the
same styles and sizes, alternating execution order and checking outputs.

### src/scroll.rs · views

| Rust item and public members | K interface |
|---|---|
| `Overflow::computed_pair` | `la_overflow_computed_pair` |
| `Overflow::is_scrollable` | `la_overflow_is_scrollable` |
| `BoxSizing::border_size` | `la_box_sizing_border_size` |
| `BoxStyle::is_scroll_container` | `la_box_style_is_scroll_container` |
| `BoxStyle::padding_edge_inset` | `la_box_style_padding_edge_inset` |
| `BoxStyle::gutter_extent` | `la_box_style_gutter_extent` |
| `BoxStyle::specified_border_size` | `la_box_style_specified_border_size` |
| `BoxStyle::transfer_sized` | `la_box_style_transfer_sized` |
| `BoxStyle::scrollport` | `la_box_style_scrollport` |
| `ScrollGeometry { port, overflow }` | `LaScrollGeometry` |
| `ScrollGeometry::border_overflow` | `la_scroll_geometry_border_overflow` |
| `ScrollContent` | `LaScrollContent` |
| `ScrollContent<Default>::default` | `la_scroll_content_default` |
| `has_scrollable_area` | `la_has_scrollable_area` |
| `ScrollContent::visits` | `la_scroll_content_visits` |
| `ScrollContent::border_overflow` | `la_scroll_content_border_overflow` |
| `ScrollContent::include` | `la_scroll_content_include` |
| `ScrollContent::include_in_flow` | `la_scroll_content_include_in_flow` |
| `ScrollContent::include_positioned` | `la_scroll_content_include_positioned` |
| `ScrollContent::include_flow` | `la_scroll_content_include_flow` |
| `ScrollContent::include_block_flow_end` | `la_scroll_content_include_block_flow_end` |
| `ScrollContent::shift_block` | `la_scroll_content_shift_block` |
| `ScrollContent::finish` | `la_scroll_content_finish` |

### src/paint.rs · views

| Rust item and public members | K interface |
|---|---|
| `PaintStyle { z_index, isolates }` | `LaPaintStyle` |
| `PaintFragment { node, index, bounds, visible_bounds }` | `LaPaintFragment` |
| `LayoutJob::paint_order` | `la_layout_job_paint_order` |

### src/sticky.rs · views

| Rust item and public members | K interface |
|---|---|
| `StickyConstraint { root, epoch, scroller, natural, limits, port, insets, writing }` | `LaStickyConstraint` |
| `StickyConstraint::offset` | `la_sticky_constraint_offset` |
| `LayoutJob::sticky_constraints` | `la_layout_job_sticky_constraints` |

## Ownership

* The style owner lends the physical border, gutter, writing, sizing and
  overflow fields as a LaScrollStyle. Units are signed raw sixty-fourths.
  K owns every saturation, the wide running bounds and the visit count.
  Finish copies out an optional geometry. There is no retained allocation.
* The job lends one accepted publication. K owns the traversal stacks,
  clipping, node and fragment association, stacking groups, sort order,
  sticky contexts, duplicate detection and result storage in scratch
  lent by the caller. A changed revision invalidates a projection.
  Never publish partial results. The caller drops scratch on refusal or trap.
* Reads of fragments, styles, published children, lengths and paint values
  belong to their respective producers. K requests them synchronously.
  The adapter forwards those requests and copies completed values into
  the Rust return types. A sticky snapshot survives subsequent job writes
  and scrolling uses only the snapshot.
