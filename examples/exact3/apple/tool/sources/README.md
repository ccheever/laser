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
  one million header inputs in two modes and one million literal edits,
  checks adapter substitutions and verifies ten mutation records.
- `./check.sh probes` runs the 11 host boundaries and 14 patch cases
  with 1,000 generated edits for iteration. `./check.sh providers` checks
  the four original image modules, the changed replies and the sequential
  schema replay. Both modes omit sweeps and preserve evidence.json.
- `./check.sh record` explicitly replaces the committed Rust answers and
  pre-projection refusals. Use the differential check after reviewing them.
- `./check.sh bench` prints the four paired workloads and writes
  [benchmark.json](benchmark.json).

## Tests that reach other K owners

The Rust tests are unchanged. The publisher build uses the published
apple/images order and generated AimStore owner. The other build links
the lead’s selection adapter. The harness counts only named tests with
completed calls. For each test at least one changed K result must cause
that same test to fail. The selection-only case makes no publisher call.
The native runs share the Rust contract compiler, engine and test driver.
They provide no evidence for equivalent end-to-end Wasm execution.

The schema oracle separately records the image deltas of all 61 revisions
and Rust Snapshot’s two expected rows. K updates a private nested record
array in place and checks the source bytes and the full style payload at
each step. The production group does not acquire an image store. The new
array and patch cursor are confined to fixture replay.

## Ownership and scaffolding

K owns the callback decisions, output sizing, declaration scan, temporary
byte and offset arenas, request transitions and ordering. The caller lends
validated Format 7 columns. A negative byte count requests that much
capacity. The status must also indicate valid output before publication.
A job owns its three cells until completion. The bridge executes one
synchronous request at a time, returning the provider error unchanged.
Only the original immutable image-edge literal is materialized from K
at build time. See [NOTES.md](NOTES.md) for the wire formats.

The group has 446 production K lines. The oracle has 1,867 Python and
Rust lines including its Rust templates, plus 146 K lines of fixture logic and
controls and 167 K lines of standalone boundary tests in repro/. The handwritten adapter has 283 Rust lines and borrows the first
43 lines of selection's view projection in scratch. The driver, other
groups' code, generated bindings and tests, vendor files, controls,
oracle and adapter earn no production coverage. The catalogue in the
bridge holds static provider loans. K determines the pair index.

See [coverage.csv](coverage.csv) for every assigned path and
[research.md](research.md) for the limitations and measurements.

## Publisher baseline

For a separate process comparison run `python3 -B oracle/provider_timing.py`
from this directory with the lane environment sourced, RUST_TREE pointing
to the Rust checkout and AT_SDKROOT set as in check.sh on macOS. It
rebuilds the optimized publisher and test drivers, checks the seven
publisher cases and writes [provider-benchmark.json](provider-benchmark.json).
The integrated result is too noisy to support adoption.
