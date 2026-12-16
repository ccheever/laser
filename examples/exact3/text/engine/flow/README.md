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
  Items type lends stack storage to te_inline_update. K finds the last
  matching generation, truncates through a matching close and propagates
  decoration from enclosing boxes. A short loan asks for another row
  without changing any stack entry. The adapter retains initialized
  slots after a close. K reads only the committed prefix and writes a
  new opening row before increasing the depth. Rust retains the typed projections,
  live layout values, release holds and contiguous cache. Native item-owner
  tests are separate. The public result type still uses Rust for some
  edge iterators, cell copying and shaping handles. K selects the
  side tables and publishes the matching words. Rust materializes
  the public layout values. The standalone helpers in views.lsrk
  take the published prefix and its sorted edge arena. Use
  te_flow_edges_at for an exact range including ties. A negative
  te_flow_opening_decoration skips a close. Zero means paint only.
  The source endpoints can come from different input runs.
* The integrated [edge cursor](edges.lsrk) requests individual rows
  from the current shared borrow of the public edge vector. K chooses
  both bounds of an equal range and scans tied rows for an opening.
  The continuity query checks both styles before seeking the first
  edge strictly after the left cell. Only phase 3 requests kind and
  paint fields. No index is retained across calls. The 160
  [stock queries](oracle/edges.rs) replace the vector between calls
  and include missing keys, empty ranges, style changes and native
  maximum offsets. The Rust caller still owns the typed rows and
  exposes the returned range as a borrowed iterator.
* The integrated fixture lookup for `tests/collapse_normal.rs` calls
  both original test functions with a recording hook. The typed oracle
  also compiles the private pinned items, whitespace and work modules
  verbatim to observe poll counts and remaining credit. The host
  implements no whitespace transitions.
