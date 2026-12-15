# exact-game-tiles

Experimental port with a failing integration gate. See [coverage](coverage.csv) for the highest rung
supported per Rust file and [research](research.md) for missing evidence. Rust names refer to the re-exports at the crate root.
K functions have the prefix `gt_`, constants `GT_`. Slices are borrowed for
one call. The caller supplies capacity and releases it after the last snapshot.
K decides which rows to reserve, write, retire and publish. A refusal returns
a code or required capacity. Discard unpublished work on trap.

| Rust surface | K counterpart | State and responsibility |
|---|---|---|
| SOLID, ONE_WAY, FLIP_X, FLIP_Y, CHUNK, HALF_DEPTH | same names with constant prefix | immutable |
| Cell {tile, flags}, EMPTY, Default | packed cell word, EMPTY | bits 0–15 tile, bits 16–23 flags, low four flag bits accepted on write |
| Rect {min, max}, cells | rect, next | exclusive maximum, iterator owns cursor |
| Layer, Default, Clone, PartialEq, seed_identity_equality | sorted chunk rows, equal, identity fault | snapshot retains initialized prefix, debug identity compares handles |
| Layer::get, set, fill | get, prepare, set, next | K owns chunk search, growth request and mutation |
| Layer::rectangle, rectangle_work | next, band, rectangle | iterator owns band cache and resolution count |
| Layer::solid_at, platform_at | solid, platform | read snapshot |
| Layer::changes, chunks, chunk_map | page, resolve, changed, changes, count, borrowed Rust PagedMap | snapshot owns canonical keys and cells |
| Layer::digest, PagedResource::paged_hash, paged_difference | digest, first, difference_row | K hashes canonical bytes and selects the first differing key, engine renders the difference |
| Data for Cell and Layer, list(), Resource, Look | cell_to, cell_from, encode, admit, decode | The engine owns field metadata, reader offsets and component registration |
| Layer::from_text, to_text, TextError::{Legend,Ragged,Unknown,Extent} | parse, spell, statuses 1–4 | K validates before publishing, caller discards rejected layer |
| crosses_top | crosses_top | pure tolerance test |
| TileHit {cell, touch} | hit words | query owns best hit or yields a callback request |
| Layer::overlap, seed_overlap_fringe, ray, sweep_box, sweep, sweep_work, seed_sweep_listed | query, select, append, best | K owns bounds, scan, cache, first hit ordering and work, caller services hit sink |
| Obstacles {layer, entity, on}, Source::{owner,on,sweep,overlaps} | borrowed snapshot and owner fields, query | host lends entity and mask |
| Obstacles::changes | changes, region, retain | observer retains previous snapshot, K selects replacement |
| TileLayer {cells, layer, order, blend}, new, TileLook::tiles | snapshot with style, style defaults, look projection | renderer holds snapshot, host supplies typed projection |
| Tiles, new, counter, report_index | policy, scope, work, bind and payload | producer owns scoped slots and rebuild count |
| Tiles::seed_forget_removed, seed_ignore_alpha, seed_ignore_blend, seed_layer_depth, seed_unscoped, seed_retain_slots, seed_rebuild_all | policy flags and depth request | producer and sprite backend |
| Producer for Tiles and PictureTiles, register, sync, draw, report | policy, dirty, preflight, plan, sprites, renderer requests | K selects registration and record deltas, renderer owns draw and report |
| ReportIndex, ChunkReport {owner, chunk, rect, tiles}, chunk_report | bind, payload and report | K groups in encounter order, host lends opaque payload and owner identities |
| Tiles::of, of_with, PictureTiles, drawing, tiles | kept, sync, picture handle and typed look projection | producer owns waiting and frame selection, shelf owns textures |
| PictureTiles::seed_picture_scan, picture_work, seed_cells_unchecked, Producer::forget_view, layer | unchecked, sync, sprite backend requests | backend owns pending payload visits and borrowed bytes |
| fixture::main, picture_wait_wasm::picture_arrived | fixture, stage, start, pixels, catalogue, arrival and arrived | examples invoke game, renderer and host |

## Runtime boundary

* A snapshot contains a sorted prefix of 66 signed words per chunk.
  K validates an edit before requesting unique storage. The host supplies
  Rc storage, releases it at the last reference and invalidates the digest
  cache on a published write. K encodes 200 bytes per keyed chunk, checks
  key order on load and computes the cached or fresh digest. Rust mirrors
  each published row into the engine PagedMap for public typed borrows.
  The scratch engine exposes page span, shared-page identity and physical
  keys. K discovers candidate keys, orders them with a heap, eliminates
  duplicates, compares canonical rows and selects the values to publish.
  The adapter reports actual page-slot and unique-candidate probes to the
  store. The host supplies schema, field plans, count framing, reflection,
  value rendering and typed storage. Both record payloads go through K.
  Iterators and fills repeatedly service the K rectangle cursor.
* A query retains a 67-word cursor. K advances before yielding a hit with
  status 2. Rust lends the stable snapshot, entity, mask and shape, invokes
  the sink and formats diagnostics. K requests list capacity, writes and
  reduces the debug contacts and chooses whether to retain or replace the
  observer snapshot.
* K indexes owner and view identities and compacts retired entries. The
  adapter retains typed snapshots at those indices and supplies a 4,099-word
  slot buffer per live entry. K preflights capacity, emits removals before
  writes, maintains a sorted payload index and computes the work counter.
  The host publishes the counter through the shared Rust handle and
  translates commands to the sprite API. K requests cell or frame writes
  and pending resolution. The 2D engine supplies textures, drawing, reports
  and borrowed renderer memory.
* The fixture driver supplies the scenario digest and writes the returned
  bytes. The arrival driver services K setup and synchronization requests
  with a Rust Game, simulation, asset shelf, renderer and upload closure.
  K supplies the camera, instance, asset bytes, sequence and tint decision.

The ten local implementation files total 1,102 K lines. Scaffolding has
1,205 Rust lines in `oracle/adapter` including build and projection code
and 1,239 Rust lines in the oracle and example drivers. The bindings,
drivers, tests, generated vectors and vendored code are excluded from
ported lines. The adapter has significant storage and conversion costs.

## Reproduction

Set `RUST_TREE` to the Exact3 root and provide `LASER`, `LASER_LEAN_CHECK`,
`CARGO_TARGET_DIR`, `LASER_CACHE_DIR` and the pinned Rust toolchain.
Supply `K_PIN` (or `LASER_PIN`) and `EXACT3_PIN` in the environment.
The harness fingerprints the executed binary and queries rustc.
Cargo uses offline locked builds with release LTO disabled for direct
rustc links. Before building, check.sh validates vendor/base against
the newest published snapshot in the same checkout. It prints every
matching revision for each file and rejects stale or edited copies.

| Command | Scope |
|---|---|
| `./check.sh build` | Join the files listed in modules, Lean verification and release ABI plus static library. No Rust input |
| `./check.sh replay` | Reharvest against stock Rust, check committed bytes, run native optimized, forced-check sanitizers, Pilot and wasm32 in Node |
| `./check.sh generated` | Compare seeded text, spelling, save and Cell cases with stock Rust, including malformed inputs and error offsets |
| `./check.sh skips` | Compare the stock witness and examples with the adapter and disable each K call individually. Uses library targets only, without the GPU test dependencies or wasm linker |
| `./check.sh harvest` | Deliberately refresh oracle/vectors.lsrk and replay it |
| `./check.sh` | Build, replay, mutation survey, seeded three-arm faults, stock and adapter Cargo tests, examples and evidence.json. Exits nonzero on integration failure, timeout or unexplained survivor |
| `./check.sh seeds` | Additional kmutate survey on each local K file. Results under the target directory's sibling tiles/seeds. Raw exit includes equivalent mutants |
| `./check.sh bench` | Alternate optimized Rust and K on 930,000 crossing decisions per sample and compare checksums. Raw paired nanoseconds and input bytes |

For a limited offline registry, replay and harvest also link the stock
fixture directly against Cargo library artifacts. They still require the
wasm linker and Node. The full command always runs the unfiltered Cargo
suite, the Cargo examples and the separate fault build. Only that command
writes evidence.json.

The overlay replaces all four Rust source files in scratch. It appends
private-field transport methods to scratch copies of collide, render-core,
store and core. It checks the source replacements, compares every tiles test
file byte for byte and checks for K symbols in three test binaries.
The Cargo tests remain unchanged. A subsequent build replaces individual
ABI calls with early returns using [the skip inventory](oracle/skips.tsv).
It checks the stock trace before activating any fault and requires a
changed result or failure for each reached skip.

Report vectors compare NaN results by class. Every other floating-point
result is compared by bits, including the sign of zero. Two equal zeros
select the second operand in the measured Rust chunk-report code.

On Linux the check can use a locally
available Chromium SwiftShader ICD if the caller has selected no driver.
The full command still exits nonzero here. The workspace demands Bun
1.4.5 or newer and the active Bun is 1.3.14. Run `repro/check.sh` for the
isolated floor comparison and actual failing stock test. See the
[stock output](oracle/stock-failures.txt) and
[adapter output](oracle/adapter-failures.txt).
