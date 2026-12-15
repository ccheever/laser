# game/id-pass in Laser K

Experimental interface at Exact3 fa6a2bcc. Run ./check.sh in this directory for verification and ./check.sh bench for paired samples. See coverage.csv for implemented paths. The table specifies the intended interface, including pending entries. A failed call discards unpublished scratch. Ordinary refusals retain their reported progress.

## Ownership

- **encoding** K validates and packs raw words. Error tags retain the offending payload.
- **table** K controls disjoint ranges, allocation cursors and record lookup. Foreign strings and owners cross as borrowed values.
- **buffer** K validates sizes, reads pixels and accumulates bounds and ordered counts. The caller holds the report and readback.
- **geometry** K validates meshes, transforms vertices, rasterizes depth and mask coverage and plans commands. Device resources stay with the executor.
- **gpu_frame** K orders the frame. Device handles and draw payloads belong to the caller.

## Interface

The owner of each row is specified by its module above. Public fields and cases travel with the enclosing type. Rust reexports share the original row.

| Module | Rust item | K name or boundary |
|---|---|---|
| encoding | MAX_OBJECT_ID | idp_max_object_id |
| encoding | IdError | idp_id_error |
| encoding | encode_id | idp_encode_id |
| encoding | decode_id | idp_decode_id |
| table | IdRecord | idp_id_record |
| table | ProducerIdTable | idp_producer_id_table |
| table | ProducerIdTable::new | idp_producer_id_table_new |
| table | ProducerIdTable::reserve_producer | idp_producer_id_table_reserve_producer |
| table | ProducerIdTable::register | idp_producer_id_table_register |
| table | ProducerIdTable::get | idp_producer_id_table_get |
| table | ProducerIdTable::has_translucent | idp_producer_id_table_has_translucent |
| buffer | OwnerRef | idp_owner_ref |
| buffer | OwnerRef::matches | idp_owner_ref_matches |
| buffer | PickHit | idp_pick_hit |
| buffer | ExactCoverage | idp_exact_coverage |
| buffer | ExactVisibility | idp_exact_visibility |
| buffer | IdBuffer | idp_id_buffer |
| buffer | IdBuffer::from_rgba8 | idp_id_buffer_from_rgba8 |
| buffer | IdBuffer::from_strided | idp_id_buffer_from_strided |
| buffer | IdBuffer::from_readback | idp_id_buffer_from_readback |
| buffer | IdBuffer::dimensions | idp_id_buffer_dimensions |
| buffer | IdBuffer::pick | idp_id_buffer_pick |
| buffer | IdBuffer::pick_region | idp_id_buffer_pick_region |
| buffer | IdBuffer::coverage | idp_id_buffer_coverage |
| buffer | audit_visibility | idp_audit_visibility |
| geometry | IdVertex | idp_id_vertex |
| geometry | IdAlphaMask | idp_id_alpha_mask |
| geometry | IdDrawItem | idp_id_draw_item |
| geometry | IdScene | idp_id_scene |
| geometry | IdScene::validate | idp_id_scene_validate |
| geometry | ID_GEOMETRY_WGSL | idp_id_geometry_wgsl |
| geometry | ID_GEOMETRY_WGSL | idp_id_geometry_wgsl |
| geometry | geometry_id_selection | idp_geometry_id_selection |
| geometry | geometry_id_vertex_layouts | idp_geometry_id_vertex_layouts |
| geometry | build_geometry_id_frame | idp_build_geometry_id_frame |
| geometry | build_geometry_id_frame_with_shader | idp_build_geometry_id_frame_with_shader |
| geometry | rasterize_geometry_id | idp_rasterize_geometry_id |
| geometry | audit_geometry_visibility | idp_audit_geometry_visibility |
| gpu_frame | IdTargetSpec | idp_id_target_spec |
| gpu_frame | build_id_readback_frame | idp_build_id_readback_frame |
