# Apple snapshot group

The lead owns the three published snapshot paths. This group consumes
the same frozen types.lsrk as the other groups. Table numbers, IDs, ranks,
lengths and byte offsets use u32. Position and parent answers use signed
64-bit values with -1 for absence. A zero or maximum node ID is valid.

| Rust boundary | K operation | Storage and lifetime |
|---|---|---|
| Held, create, apply, seed_base, wrong_base, whole, free | apple_snapshot_apply, apple_snapshot_base | The consumer owns the accepted forest and side projections. A failed stage leaves the prior publication intact. |
| header, node, parent, children, font, text, name, role, inert, accepts_target | apple_snapshot_parent, apple_snapshot_children, scene_item, scene_inert, scene_resolve_entries | Typed scene loans expire on apply. The name loan also expires on the next name request. |
| all, place, order, apply_measured, has_modal, entries, error | apple_snapshot_walk, apple_snapshot_place, apple_snapshot_modal | Cache slots belong to the consumer. Publication invalidates both orders. |
| scroll_extent, grid_update, pixel_rect | apple_snapshot_extent, scene_sparse_update, scene_sparse_frame | The grid owns sparse slots and changed rows. A frame result is a value. |
| row, side_text, node_table_mask, title, admits_canvas | apple_snapshot_mask and the scene catalogue | Side row and text loans belong to the consumer. |
| visit_reorders | apple_snapshot_reorder | Borrow AppleReorderRow and the corresponding UTF-8 bytes for one callback. |
| revision_fixture, observe | apple_snapshot_observe | The consumer publishes a complete output only when the caller lends enough space. |

The table describes intended boundaries. See coverage.csv for implemented
portions. Typed scene storage, side catalogue and platform calls still
in Rust are tracked separately from K algorithm evidence.
