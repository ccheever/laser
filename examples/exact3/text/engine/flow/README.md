# Text collection and whitespace

Run `./check.sh` for the flow differential suite. The parent check also
runs the original Rust tests and dependents through the adapter. The
public mapping is in the [engine index](../README.md). Work and layout
types come from the shared engine and vendor declarations.

* The standalone TeItemsOwner owns text, item rows, the stack and
  UTF-16 pairs. It accepts a byte limit on each append. It can refuse
  before changing state or poison an unpublished operation on a failed
  internal allocation. Drop a poisoned session. Typed payloads are row
  IDs. The controller supplies controls from the bidi producer as a
  virtual text batch. Attach a release arena and transfer the logical
  chunks to layout's FIFO before destroying the session.
* TeFlowOwner freezes an item loan through retry. Under a scheduled
  Work it can pause at an item, a scalar, an edge or a lookahead.
  Compaction overwrites only consumed rows. Cell readout returns six
  words per row in byte, packed scalar, source start, source end, style
  and original item order. Edge readout returns byte and item ID.
  The project method writes seven words per cell. The first five
  match read. The last two are the atomic item ID and the cell index
  needing a space or hyphen shape. Missing entries are 0xffffffff.
  Properties bits 0 through 4 indicate sources, styles, paint positions,
  out-of-flow places and byte indices. The session refuses reads before
  completion. A repeated finish invalidates the session. Drop it to
  release storage, including on cancellation.
* The adapter supplies the Rust caller's typed fields and storage for
  returned views. It uses K for text run boundaries, virtual scalars,
  UTF-16 map construction and lookup, cell predicates, mode decisions,
  normal collapse and the charged paragraph transformation. The pinned
  Items type still carries the Rust open stack and projections, live
  layout values, release holds and contiguous cache. Native item-owner
  tests are separate. The public result type still uses Rust for some
  edge iterators, cell copying and shaping handles. K selects the
  side tables and publishes the matching words. Rust materializes
  the public layout values. The standalone helpers in views.lsrk
  take the published prefix and its sorted edge arena. Use
  te_flow_edges_at for an exact range including ties. A negative
  te_flow_opening_decoration skips a close. Zero means paint only.
  The source endpoints can come from different input runs.
* The integrated fixture lookup for `tests/collapse_normal.rs` calls
  both original test functions with a recording hook. The typed oracle
  also compiles the private pinned items, whitespace and work modules
  verbatim to observe poll counts and remaining credit. The host
  implements no whitespace transitions.

## Public interface at fa6a2bcc

The table lists the K contracts. Coverage distinguishes standalone
operations from those reached by the Rust adapter. The type declarations
and tag order come from the engine schema and PLAN. A box payload refers
to the caller's live layout data. Each item owns its two half-open ranges.
The flow owns the collapsed cells and their new byte positions.

| Rust | K | State |
|---|---|---|
| `mod items` | `flow/` | Items owner and typed projection |
| `ItemKind` | `TeItemKind` | Items owner and typed projection |
| `PlaceRule` | `TePlaceRule` | Items owner and typed projection |
| `ItemKind::glyphless_interval` | `te_item_kind_glyphless_interval` | Items owner and typed projection |
| `Item` | `TeItem` | Items owner and typed projection |
| `Items` | `TeItems` | Items owner and typed projection |
| `Items::plain` | `TeItemsOwner.append` with source and style zero | Items owner and typed projection |
| `Items::text` | `te_items_text` | Items owner and typed projection |
| `Items::items` | `te_items_items` | Items owner and typed projection |
| `Items::utf16_offset` | `te_items_utf16_offset` | Items owner and typed projection |
| `Items::push_text` | `te_items_push_text` | Items owner and typed projection |
| `Items::push` | `te_items_push` | Items owner and typed projection |
| `Items::push_bidi_edge` | `TeItemsOwner.append` with virtual_edge and bidi controls | Items owner and typed projection |
| `AtomicCell` | `TeAtomicCell` | Flow owner and typed projection |
| `Cell` | `TeCell` | Flow owner and typed projection |
| `Cell::byte` | `te_cell_byte` | Flow owner and typed projection |
| `Cell::ch` | `te_cell_ch` | Flow owner and typed projection |
| `Cell::is_text` | `te_cell_is_text` | Flow owner and typed projection |
| `Cell::is_forced_break` | `te_cell_is_forced_break` | Flow owner and typed projection |
| `Cell::is_tab` | `te_cell_is_tab` | Flow owner and typed projection |
| `Cell::is_soft_hyphen` | `te_cell_is_soft_hyphen` | Flow owner and typed projection |
| `Cell::is_empty_inline` | `te_cell_is_empty_inline` | Flow owner and typed projection |
| `Cell::is_undecorated_empty` | `te_cell_is_undecorated_empty` | Flow owner and typed projection |
| `Cell::is_bidi_control` | `te_cell_is_bidi_control` | Flow owner and typed projection |
| `Cell::is_atomic` | `te_cell_is_atomic` | Flow owner and typed projection |
| `Cell::is_place` | `te_cell_is_place` | Flow owner and typed projection |
| `Cell::is_outside_line_breaking` | `te_cell_is_outside_line_breaking` | Flow owner and typed projection |
| `Cell::is_glyphless_interval` | `te_cell_is_glyphless_interval` | Flow owner and typed projection |
| `Flow` | `TeFlow` | Flow owner and typed projection |
| `Flow::source_start` | `te_flow_source_start` | Flow owner and typed projection |
| `Flow::source_end` | `te_flow_source_end` | Flow owner and typed projection |
| `Flow::source` | `te_flow_source` | Flow owner and typed projection |
| `Flow::style` | `te_flow_style` | Flow owner and typed projection |
| `Flow::atomic` | `te_flow_atomic` | Flow owner and typed projection |
| `Flow::cell_kind` | `te_flow_cell_kind` | Flow owner and typed projection |
| `Flow::styles_valid` | `te_flow_styles_valid` | Flow owner and typed projection |
| `Flow::index` | `te_flow_index` | Flow owner and typed projection |
| `Flow::byte` | `te_flow_byte` | Flow owner and typed projection |
| `mod whitespace` | `flow/` | Caller, no retained state |
| `collapses` | `te_collapses` | Caller, no retained state |
| `wraps` | `te_wraps` | Caller, no retained state |
| `phase_one` | `te_phase_one` | Flow owner |
| `Trailing` | `TeTrailing` | Caller, no retained state |
| `phase_two` | `te_phase_two` | Caller, no retained state |
| `collapse_normal` | `te_collapse_normal` | Caller, no retained state |
