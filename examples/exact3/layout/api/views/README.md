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

## Build and evidence

Run from the group directory. Set LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR
and CARGO_TARGET_DIR. Set RUST_TREE to the pinned Exact3 workspace for
the oracle and benchmark. All generated workspaces, build products and
compiler bindings stay under the target directory.

| Command | Scope |
|---|---|
| `./check.sh build` | Native and wasm32 Lean verification and release builds without Rust source |
| `./check.sh` | Stock and instrumented Rust, three-arm replay, Wasm, mutations, adapter suites and evidence.json |
| `./check.sh bench` | Paired optimized scrollport samples and process peak RSS |
| `../check.sh build` | Lead's combined build including all landed groups |

SOURCES specifies the six production files in order. The group check uses
the lead's shared, vendored unit and core sources. The lead build includes
the other groups. K uses the core ratio transfer and physical writing
direction functions. The tree owns style admission, the graph owns the
fragment and space stores, scene supplies published-child lookup, and
lengths owns the length evaluator. The differential and integration adapters
use the original producers for these contracts. The job owns the development
turn assertion and supplies the last root run serial as the revision.

The oracle reuses the lead's Python build and workspace helpers. It adds
798 Rust lines for input collection, reference calls and timing, 546 Rust
lines under `oracle/adapter` including the shared wire conversions, 61 Python
lines to prepare that adapter, 385 other Python lines, 225 K lines for
the ABI and replay, and 32 JavaScript lines for Wasm. None count toward
the 830 production K lines or the three coverage rows. The compressed
vectors contain raw little-endian words. A changed vector fails the check.
Two debug subtraction panics in each value generator are caught reference
outcomes. The tests compare the encoded outcomes after both runs.

## Projection protocol

Use `la_views_step` with a private zeroed word buffer. Start with action
zero and a seven-word request holding sticky mode, root presence, root ID,
viewport width and height, and origin x and y. Pass the same revision and
the returned action with each reply. A result of 17 asks the storage owner
to grow the loan while preserving the previous words. Submit the same
reply again. A result of zero publishes the list at word 8 with its count
at word 10. Discard all storage after copying the result or on failure.
Offsets always refer to this loan. See [the adapter](oracle/adapter/project.rs)
for the complete word layouts.

| Action | Producer reply |
|---|---|
| 1 | Paint fragment, current key check inputs, scroll style and placed children |
| 2 | Accepted root node for document order |
| 3 | Display, float, text presence and position |
| 4 | Paint callback result and document children with item order fields |
| 5 | Root key, liveness, epochs and writing for sticky validation |
| 6 | Sticky fragment and style fields, including its space handle |
| 7 | Resolved insets for port height and width in TRBL order |
| 8 | Resolved margins for the inline percentage basis of the requested space |
| 9 | Published children and offsets for the current sticky frame |

Codes 10–16 distinguish unsupported space, the two paint refusals, three
sticky refusals and a length diagnostic. Codes 18 and 19 indicate protocol
misuse and a capacity beyond u32 addressing. An invalid reply or a trap
invalidates unpublished work. The caller must supply a valid backing store
and well-formed producer values, including valid tags and lengths.
