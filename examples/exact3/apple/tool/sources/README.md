# Apple build sources

The build owns the validated plan and its Format 7 columns, paths, temporary buffers and
result lifetimes. A selector retains no loans. The adapter materializes returned values only after a successful call.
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

## Checks

Run `./check.sh` after sourcing the lane environment. It uses RUST_TREE
for the pinned Rust workspace and writes a disposable copy under
CARGO_TARGET_DIR. It compares the complete set of failing names and the
pass counts with the stock run. A matching stock failure stays in
[evidence.json](evidence.json) and prevents rung 3 credit.

- `./check.sh build` compiles the release library with Lean without reading Rust.
- `./check.sh replay` runs the committed vectors, K boundary cases and scene
  mutation on native builds and Pilot. Wasm runs the unchanged suite in Node.
- `./check.sh differential` also regenerates the Rust answers, compares
  one million generated header inputs, runs the adapter substitutions
  and verifies all eight mutation surveys.
- `./check.sh record` explicitly replaces the committed Rust answers and
  pre-projection refusals. Use the differential check after reviewing them.
- `./check.sh bench` prints the four paired workloads and writes
  [benchmark.json](benchmark.json).

## Ownership and scaffolding

K owns the callback decisions, output sizing, declaration scan, temporary
byte and offset arenas, request transitions and ordering. The caller lends
validated Format 7 columns. A negative byte count requests that much
capacity. The status must also indicate valid output before publication.
A job owns its three cells until completion. The bridge executes one
synchronous request at a time, returning the provider error unchanged.
Only the original immutable image-edge literal is materialized from K
at build time. See [NOTES.md](NOTES.md) for the wire formats.

The group has 446 production K lines. The oracle has 1,226 Python and
Rust lines including its Rust templates, plus 54 K lines of boundary
tests. The handwritten adapter has 283 Rust lines and borrows the first
43 lines of selection's view projection in scratch. The driver, other
groups' code, generated bindings and tests, vendor files, controls,
oracle and adapter earn no production coverage. The catalogue in the
bridge holds static provider loans. K determines the pair index.

See [coverage.csv](coverage.csv) for every assigned path and
[research.md](research.md) for the limitations and measurements.
