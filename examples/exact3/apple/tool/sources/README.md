# Apple build sources

The build owns the validated plan and its Format 7 columns, paths, temporary buffers and
result lifetimes. A selector retains no loans. The following is the interface plan.
See [coverage.csv](coverage.csv) for implemented and verified paths.

| Rust item in src/build | K counterpart | State and publication |
| --- | --- | --- |
| scene_headers::scene_headers | at_scene_headers | K chooses a handle into the immutable scene and scene-images catalogue. Both static strings have the same handle. |
| images::IMAGE_EDGES | AT_SOURCES_IMAGE_EDGES | K owns the immutable Swift literal. |
| images::uses_symbol_paint, uses_edges | at_sources_symbol_paint, at_sources_edges | Borrow bindings in selection order. |
| images::attach_sources | at_sources_attach | K chooses and orders Swift paths. Build adopts the list. |
| images::ImageEvents, Default, Clone, Copy, Debug | AtImageEvents | Build stores two independent u8 flags, initially zero. Value copies have no leases. Debug formatting belongs to the test host. |
| images::ImageEvents::select, any, emit | at_sources_select, at_sources_any, at_sources_emit | K examines node handler ranges and emits the enabled Swift callbacks into one exclusive window. |
| images::plan_uses_image_load | at_plan_uses_image_load | K selects with images enabled and no override. |
| images::refresh_assets, copy_assets | at_sources_assets | K orders existence, removal and resident copy requests. Resident owns recursion. Build owns the path loans and provider errors. |
| images::image_api, image_api_from | at_sources_image_api | K checks exports and builds C and Swift bytes or the first error. |
| vectors::archive_recipes | at_sources_recipes | K enumerates target, suffix, images and package in Cargo argument order. |
| vectors::swift | at_vectors_emit | K orders SDK, cache and Swift requests. Build holds command bytes and adopts the archive on success. |

Run ./check.sh in the sourced lane environment with RUST_TREE pointing at the pin.
Run ./check.sh bench for paired timings. The oracle and adapter are scaffolding.
