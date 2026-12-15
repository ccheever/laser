# Grid geometry

These two modules expose crate-private operations. The frame owns all
returned geometry and any slots it references. Style, calc, tree and
constraint inputs are synchronous loans. No fragment holds, publication
rights or budget credits pass into these helpers. K owns local drafts,
the traversal limits, rounding, saturation and diagnostic order. Only
a successful constructor publishes its fields. A failed operation
discards its draft and a trap discards the call with unknown charge.

## Interface map

| Rust item | K counterpart | State |
|---|---|---|
| as_self | gd_as_self | AlignItems to AlignSelf value |
| resolve_alignment | gd_resolve_alignment | GdAlignment by value |
| ContentAlign, From JustifyContent, From AlignContent | GD_CONTENT_* tags, gd_justify_content, gd_align_content | Start through Stretch in plan order |
| sides, logical_sides, logical_edges | gd_sides, gd_logical_sides, gd_logical_edges | LaLayoutSides and a TRBL permutation for any Copy payload |
| logical_size, physical_size, physical_offset | gd_logical_size, gd_physical_size, gd_physical_offset | Axis pair, LaLayoutSize and LaLayoutPoint |
| union, border_box | gd_union, gd_border_box | LaLayoutRect by value |
| BoxGeometry, new | GdBoxGeometry, gd_box_geometry_new | Frame owns writing, padding, border, start, edges, basis, definite_block, ratio_minimum, limits, available, env, align and private ratio, ignore_own_size and ratio_edges |
| clamp, transfer, set_ratio_size | gd_box_geometry_clamp, gd_box_geometry_transfer, gd_box_geometry_set_ratio_size | Only set_ratio_size edits basis and ratio_minimum |
| cyclic_baseline, item_alignment | gd_cyclic_baseline, gd_item_alignment | Boolean and GdAlignment |
| ItemGeometry, new | GdItemGeometry, gd_item_geometry_new | Frame owns align, safe, margin, constraint space, origin, size, fit_inline |
| ratio_block_size, baseline, offset | gd_item_geometry_ratio_block_size, gd_item_geometry_baseline, gd_item_geometry_offset | Optional size, optional baseline with last flag and i64 origin adjustment |
| box_edges, resolve_fit_inline_width | gd_box_edges, gd_resolve_fit_inline_width | Resolved units or first diagnostic |
| apply_container_inline_keywords, clamp_stretch | gd_apply_container_inline_keywords, gd_clamp_stretch | LaMinMaxSizes and a fallible border size |
| row_dependent_ratio, non_scrolling_overflow | gd_row_dependent_ratio, gd_non_scrolling_overflow | Boolean |
| natural_grid_item, natural_box, min_h_unbounded, row_track_independent | gd_natural_grid_item, gd_natural_walk, gd_min_h_unbounded, gd_row_track_independent | K owns depth, remaining child count and track traversal. Tree retains every node. |

See [coverage](../coverage.csv) for the live adapter boundary. The six
files in SOURCES build in both checks. Run ./check.sh for the Rust
harvest, byte comparison through the native adapter, three test arms,
Wasm replay and mutation checks.
Run ./check.sh bench for alignment and a full grid solve.

The earlier geometry lane captured 449 style inputs in oracle/vectors.bin.
The current harvest compares those results to pinned Rust before including
them in the same replay as the rest of geometry. The grid [study](../research.md)
describes the current implementation and measurements.

## Live geometry

The disposable grid overlay retains the two Rust structure declarations.
All method bodies are replaced. The accessor added in the layout API
overlay lends the two private aspect ratio words as bits. The isolated
comparison first runs the pinned Rust geometry and then compares the
entire output through that accessor and the K bindings. It uses a separate
Cargo target for the projected API.

K computes the child basis before the API resolves any table-dependent
length. The walker asks for individual node, track and child facts and
retains depth, remaining visits and stack position between replies.
Run `./check.sh walk-bench` to measure both the hint and full walk.
Run `./check.sh replay` to reuse the committed vectors and check an
unavailable root without harvesting again.
