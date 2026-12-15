# Grid support

This group owns simple_inline/support.rs and tests/grid_solver/empty_baseline.rs.
The frame lends an API tree, a calculation table, the leaf memo store and a
fragment arena. Style and unit replies last for one call. The frame keeps
each placed item and its probe space. No style or tree pointer escapes.
The group has no public Rust exports.

| Crate-private Rust interface | K interface and contract |
|---|---|
| MAX_MIN_PROBE_DEPTH, ColPlace, PlacedGridItem | GD_MAX_MIN_PROBE_DEPTH, GdColPlace and GdPlacedGridItem from the grid plan. Column starts are zero based. |
| all_zero_edges, parse_simple_placement | gd_all_zero_edges and gd_parse_simple_placement return a decision by value. |
| solve_empty_grid_item | gd_solve_empty_grid_item computes both border sizes and the height proof before publication. |
| solve_leaf_grid_item | gd_solve_leaf_grid_item asks the API for each cached measurement. An installed fixed inline constraint survives a later refusal. |
| upper_min_content_inline, exact_intrinsic_inline, item_min_inline_upper | gd_intrinsic_step uses a bounded stack and requests child and measurement facts. Unavailable inputs decline the fast path. |
| PrebuiltGuard new, set, take, drop | GdPrebuilt and a private table own one optional hold per item. Replace releases the old hold. Take transfers exactly once. Drop drains the rest. |
| ChildFragments default and drop | GdChildFragments transfers retained holds to API retirement and releases a pending root. |
| prepare_grid_frame_for_pool, recycle_grid_frame | gd_prepare_grid_frame_for_pool and gd_recycle_grid_frame choose reset operations on the frame owner's slots. Refuse reuse with outstanding holds. |

See [coverage](coverage.csv) for the implemented subset.

## Frame calls

* Pass one 32-word node projection to gd_intrinsic_step and keep its
  104-word u64 stack for the duration of one request. Status 0 declines,
  1 publishes, 2 asks for the child at the returned parent and index,
  and 3 asks for a measurement. Supply three words for the latter.
  The stack owns no node or memo references. Release it at termination.
* GdHolds owns the optional IDs and retained queue. A positive return
  below GD_BAD_HOLD encodes FragmentId plus one. Zero means empty for
  a take. The adapter calls the API release once per returned ID. During
  cancellation the API receives an iterator that owns the session.
  A normal release pops the tail. A cancelled frame drains the head.
* The frame passes its outstanding counts, capacities and measured-row
  presence bits to gd_prepare_grid_frame_for_pool. Only a successful
  result authorizes a reset. The adapter applies the mask to the live
  Rust slots. The K hold arenas die with their session. The free Rust
  frame can then receive the reset fields from gd_recycle_grid_frame.

Run ./check.sh here to regenerate [the oracle](oracle/vectors.tsv) and
[evidence](evidence.json). The replay and owner modes reuse these rows.
The bench mode measures 262,144 placement decisions per arm. At the grid
root, ./check.sh handoffs runs the joined adapter on stock tests, compares
all five sizing and placement operations and probes actual drop and frame
reuse. See the [handoff results](../oracle/handoffs.json).
