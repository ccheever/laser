# exact-game-tiles

Experimental partial port. See [coverage](coverage.csv) for the highest rung
supported per Rust file and [research](research.md) for missing evidence. Rust names refer to the re-exports at the crate root.
K functions have the prefix `gt_`, constants `GT_`. Slices are borrowed for
one call. The caller supplies capacity and releases it after the last snapshot.
K decides which rows to reserve, write, retire and publish. A refusal returns
a code or required capacity. Discard unpublished work on trap.

| Rust surface | K counterpart | State and responsibility |
|---|---|---|
| SOLID, ONE_WAY, FLIP_X, FLIP_Y, CHUNK, HALF_DEPTH | same names with constant prefix | immutable |
| Cell {tile, flags}, EMPTY, Default | packed cell word, EMPTY | low 16 bits tile, next four accepted bits flags |
| Rect {min, max}, cells | rect, next | exclusive maximum, iterator owns cursor |
| Layer, Default, Clone, PartialEq, seed_identity_equality | sorted chunk rows, equal, identity fault | snapshot retains initialized prefix, debug identity compares handles |
| Layer::get, set, fill | get, set, next | K owns chunk search, growth request and mutation |
| Layer::rectangle, rectangle_work | next, rectangle | iterator owns band cache and resolution count |
| Layer::solid_at, platform_at | solid, platform | read snapshot |
| Layer::changes, chunks, chunk_map | changed, changes, count, borrowed Rust PagedMap | snapshot owns canonical keys and cells |
| Layer::digest, PagedResource::paged_hash, paged_difference | Rust engine calls only | game core owns canonical pages and hash cache |
| Data for Cell and Layer, list(), Resource, Look | Rust derives and components macro | engine owns Rust type metadata and save wire interface |
| Layer::from_text, to_text, TextError::{Legend,Ragged,Unknown,Extent} | parse, spell, statuses 1–4 | K validates before publishing, caller discards rejected layer |
| crosses_top | crosses_top | pure tolerance test |
| TileHit {cell, touch} | hit words | query owns best hit or yields a callback request |
| Layer::overlap, seed_overlap_fringe, ray, sweep_box, sweep, sweep_work, seed_sweep_listed | query, select | K owns bounds, scan, cache, first hit ordering and work, caller services hit sink |
| Obstacles {layer, entity, on}, Source::{owner,on,sweep,overlaps} | borrowed snapshot and owner fields, query | host lends entity and mask |
| Obstacles::changes | changes, region, retain | observer retains previous snapshot, K selects replacement |
| TileLayer {cells, layer, order, blend}, new, TileLook::tiles | snapshot with style, style defaults, look projection | renderer holds snapshot, host supplies typed projection |
| Tiles, new, counter, report_index | policy and host counters, bind and payload | producer owns scoped slots and rebuild count |
| Tiles::seed_forget_removed, seed_ignore_alpha, seed_ignore_blend, seed_layer_depth, seed_unscoped, seed_retain_slots, seed_rebuild_all | policy flags and depth request | producer and sprite backend |
| Producer for Tiles and PictureTiles, register, sync, draw, report | policy, dirty, preflight, plan, sprites, renderer requests | K selects registration and record deltas, renderer owns draw and report |
| ReportIndex, ChunkReport {owner, chunk, rect, tiles}, chunk_report | bind, payload and report | K groups in encounter order, host lends opaque payload and owner identities |
| Tiles::of, of_with, PictureTiles, drawing, tiles | kept, picture handle and typed look projection | producer owns waiting and frame selection, shelf owns textures |
| PictureTiles::seed_picture_scan, picture_work, seed_cells_unchecked, Producer::forget_view, layer | sprite backend requests, policy | backend owns pending payload visits and borrowed bytes |
| fixture::main, picture_wait_wasm::picture_arrived | fixture, pixels, catalogue, arrival and arrived | examples invoke game, renderer and host |

## Runtime boundary

* A layer lends a sorted array of 66 signed words per chunk. K checks the
  insertion point and decides whether to request another row. The adapter
  allocates and detaches buffers with Rust `Rc`, marshals the edited chunk
  into core's save map, and retains that map for public borrows, hashing,
  load, comparison and pruning. The engine's changed-page walk supplies
  candidates to `gt_changed`. Picture updates use `gt_changes` directly.
* A query retains a 67-word cursor through a single call sequence. K yields
  status 2 for each callback and advances before yielding. The caller must
  keep the snapshot, shape and inputs stable. Rust supplies entity and mask,
  constructs public hit types, invokes the sink, formats errors and keeps
  the debug fault's list. K selects the best hit and the retain operation.
* A producer owns a cache for each view and owner. Rust maps those opaque
  identifiers to the previous look and a K-managed 4,099-word slot buffer.
  The adapter allocates scratch buffers, updates the shared work counter,
  translates commands to the sprite API and invokes the renderer. K checks
  the live count before edits, emits removals before writes and maintains
  a sorted index of full payload identities. Rust retains buffers and
  releases them with the last handle. The 2D backend resolves textures,
  synchronizes pending frames, draws, reports and releases view resources.
* The native example harness supplies the scenario digest and writes the
  bytes K returns. The arrival harness supplies a Rust Game, simulation,
  shelf, renderer and upload closure. The K library owns the asset bytes,
  request sequence and tint decision. No GPU backend is bundled.

There are 782 lines of local implementation K. Scaffolding includes 930
Rust lines in `oracle/adapter` (including build and projection code) and
606 in the Rust oracle and example drivers. The replay helpers and generated
vectors are separate from implementation. Neither the adapter nor vendor
sources count as ported Rust lines. The adapter still owns state and is too
large to claim a thin, fully K-owned replacement.

## Reproduction

Set `RUST_TREE` to the Exact3 root and provide `LASER`, `LASER_LEAN_CHECK`,
`CARGO_TARGET_DIR`, `LASER_CACHE_DIR` and the pinned Rust toolchain.
Provide `KPORT` with the coordinator's compiler-pin and exact3-pin files or
supply `K_PIN` and `EXACT3_PIN` explicitly. The harness also fingerprints
the executed binary and queries rustc. Cargo uses offline locked builds.

| Command | Scope |
|---|---|
| `./check.sh build` | Join the files listed in modules, Lean verification and release ABI plus static library. No Rust input |
| `./check.sh replay` | Reharvest against stock Rust, check committed bytes, run native optimized, forced-check sanitizers, Pilot and wasm32 in Node |
| `./check.sh harvest` | Deliberately refresh oracle/vectors.lsrk and replay it |
| `./check.sh` | Mutation survey, build and replay, seeded three-arm faults, stock and adapter Cargo tests, examples and evidence.json. Exits nonzero on integration failure, timeout or unexplained survivor |
| `./check.sh seeds` | Additional kmutate survey on each local K file. Results under the target directory's sibling tiles/seeds. Raw exit includes equivalent mutants |
| `./check.sh bench` | Alternate optimized Rust and K on 930,000 crossing decisions per sample and compare checksums. Raw paired nanoseconds and input bytes |

The overlay replaces all four Rust source files in scratch. It appends
private-field transport methods to the scratch copies of collide and
render-core. It checks the source replacements, compares every tiles test
file byte for byte and checks for K symbols in three test binaries.
The Cargo tests remain unchanged. The full command currently fails on
this host. One mutated parser also times out. See [stock output](oracle/stock-failures.txt) and
[adapter output](oracle/adapter-failures.txt).
