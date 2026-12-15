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
