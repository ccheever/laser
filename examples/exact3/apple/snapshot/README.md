# Apple snapshot group

The lead owns the three published snapshot paths. This group consumes
the same frozen types.lsrk as the other groups. Table numbers, IDs, ranks,
lengths and byte offsets use u32. Position and parent answers use signed
64-bit values with -1 for absence. A zero or maximum node ID is valid.

| Rust boundary | K operation | Storage and lifetime |
|---|---|---|
| Held, create, apply, seed_base, wrong_base, whole, free | apple_snapshot_apply, apple_snapshot_publish, apple_snapshot_base | The consumer owns the accepted forest and side projections. A failed stage leaves the prior publication intact. |
| header, node, parent, children, font, text, name, role, inert, accepts_target | apple_snapshot_parent, apple_snapshot_children, scene_item, scene_inert, scene_resolve_entries | Typed scene loans expire on apply. The name loan also expires on the next name request. |
| all, place, order, apply_measured, has_modal, entries, error | apple_snapshot_cached, apple_snapshot_walk, apple_snapshot_retain, apple_snapshot_place, apple_snapshot_modal | Cache slots belong to the consumer. Publication invalidates both orders. |
| scroll_extent, grid_update, pixel_rect | apple_snapshot_extent, scene_sparse_update, scene_sparse_frame | The grid owns sparse slots and changed rows. A frame result is a value. |
| row, side_text, node_table_mask, title, admits_canvas | apple_snapshot_mask and the scene catalogue | Side row and text loans belong to the consumer. |
| visit_reorders | apple_snapshot_reorder | Borrow AppleReorderRow and the corresponding UTF-8 bytes for one callback. |
| revision_fixture, observe | apple_snapshot_observe, apple_snapshot_accessible, apple_snapshot_copy_bytes | The consumer publishes a complete output only when the caller lends enough space. |

The table describes intended boundaries. See coverage.csv for implemented
portions. Typed scene storage, side catalogue and platform calls still
in Rust are tracked separately from K algorithm evidence.

## Reproduce

Run `./check.sh` here with the lane environment. Set RUST_TREE to the
pinned workspace when running outside a lane. The script prepares a
disposable Cargo workspace in CARGO_TARGET_DIR, checks the unchanged
gestures-enabled snapshot suite, and recreates each trace before and
after installing the adapter. It then exercises the same K on the
optimized, sanitizer, Pilot and Wasm backends and challenges 18 faults.
Use `./check.sh build` for the K library alone and `./check.sh mutate held`
when the Held implementation or its replay inputs change. Pass the affected
file stem explicitly. The normal run verifies the [saved sample](oracle/samples/held.json). The root script also links the
snapshot adapter into the same process as the lead adapter.

The seven local implementation files contain 388 K lines. The harness
has 677 Python lines, 403 Rust lines, 153 K test lines and 250 data rows.
The vendored providers are excluded from this tally.

The snapshot module imports AppleHeld from the frozen file and
apple_shared_held_install from [revisions.lsrk](../shared/revisions.lsrk).
The caller lends a one-row slice and the root buffer. K validates the
bounds, installs the accepted revision and marks both orders missing.
An empty cached order has length zero. A miss returns -1. Both the public
order query and the accessibility observation use the live order. The
structural traversal includes inert subtrees. Rust still supplies the
typed scene, inert flags and physical buffers.

The observation adapter lends resolved role ordinals in cached live order.
K checks the cache length and the two input spans before projecting IDs.
Only an explicit Role::None suppresses a live item. The host serializes
the result and copies exactly the byte count approved by K. That count
is zero for insufficient space and can exceed a u32 on native hosts.

The visitor imports AppleReorderRow directly from ../types.lsrk through
a by-value call into row.lsrk. Neither module copies the declaration.
Both imported modules and the consuming source are staged in scratch.
An external visitor supplies geometry in its own row. A scene visitor
receives mounted geometry for a slot and first_y for an insertion point.
Text remains borrowed for the callback.

## Native and admission configuration

Run `./check.sh native` here to build the native, typography and scene
admission configuration with gestures enabled. This has its own scratch
workspace and Cargo output. The two runs select the same eleven unchanged
tests, including the populated reorder visitor and the lazy title test.
The same command compares the measured apply path on 37 revisions,
including three refusals. [Native evidence](native-evidence.json)
records the flags, names and measured results. Each result gives
acceptance, the pair of traversal counts, structural length and live length.
The foreign visitor emits its own rows and bypasses the snapshot store.
The root check adds the K gesture and motion implementation here. The
native profile tests the foreign visitor, the session snapshot and the
independent image ABI. It removes each side of the live visitor in turn
to verify that the existing assertions observe both calls. The image
schema inserts Image at ordinal 6 in both the kind and role tables.
Admission and modal classification use a K translation for this schema.
The original numeric fields in published rows remain unchanged.
