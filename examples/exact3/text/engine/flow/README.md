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
  Successful publication is immutable. Drop the session to release
  storage, including on cancellation.
* The adapter supplies the Rust caller's typed fields and storage for
  returned views. It uses K for text run boundaries, virtual scalars,
  UTF-16 map construction and lookup, cell predicates, mode decisions,
  normal collapse and the charged paragraph transformation. The pinned
  Items type still carries the Rust open stack and projections, live
  layout values, release holds and contiguous cache. Native item-owner
  tests are separate. The public result type still uses Rust for some
  side tables, edge iterators, cell copying and shaping handles.
* The integrated fixture lookup for `tests/collapse_normal.rs` calls
  both original test functions with a recording hook. The typed oracle
  also compiles the private pinned items, whitespace and work modules
  verbatim to observe poll counts and remaining credit. The host
  implements no whitespace transitions.
