# exact-game-tiles

Experimental port. The table defines the target interface. Coverage records which
parts have evidence. Rust names refer to the re-exports at the crate root.
K functions have the prefix `gt_`, constants `GT_`. Slices are borrowed for
one call. The caller supplies capacity and releases it after the last snapshot.
K decides which rows to reserve, write, retire and publish. A refusal returns
a code or required capacity. Discard unpublished work on trap.

| Rust surface | K counterpart | State and responsibility |
|---|---|---|
| SOLID, ONE_WAY, FLIP_X, FLIP_Y, CHUNK, HALF_DEPTH | same names with constant prefix | immutable |
| Cell {tile, flags}, EMPTY, Default | packed cell word, EMPTY | low 16 bits tile, next byte flags |
| Rect {min, max}, cells | rect, next | exclusive maximum, iterator owns cursor |
| Layer, Default, Clone, PartialEq, seed_identity_equality | sorted chunk tape, equal, identity fault | snapshot retains initialized prefix, debug identity compares handles |
| Layer::get, set, fill | get, set, next | K owns chunk search, growth request and mutation |
| Layer::rectangle, rectangle_work | next, rectangle | iterator owns band cache and resolution count |
| Layer::solid_at, platform_at | solid, platform | read snapshot |
| Layer::changes, chunks, chunk_map | changes, count, borrowed rows | snapshot owns canonical keys and cells |
| Layer::digest, PagedResource::paged_hash, paged_difference | map digest and difference requests | game core owns canonical pages and hash cache |
| Data for Cell and Layer, list(), Resource, Look | schema and registration requests | engine owns Rust type metadata and save wire interface |
| Layer::from_text, to_text, TextError::{Legend,Ragged,Unknown,Extent} | parse, spell, statuses 1–4 | K validates before publishing, caller discards rejected layer |
| crosses_top | crosses_top | pure tolerance test |
| TileHit {cell, touch} | hit words | query owns best hit or yields a callback request |
| Layer::overlap, seed_overlap_fringe, ray, sweep_box, sweep, sweep_work, seed_sweep_listed | query, select | K owns bounds, scan, cache, first hit ordering and work, caller services hit sink |
| Obstacles {layer, entity, on}, Source::{owner,on,sweep,overlaps} | borrowed snapshot and owner fields, query | host lends entity and mask |
| Obstacles::changes | changes, region, retain | observer retains previous snapshot, K selects replacement |
| TileLayer {cells, layer, order, blend}, new, TileLook::tiles | snapshot with style, style defaults, look projection | renderer holds snapshot, host supplies typed projection |
| Tiles, new, counter, report_index | producer state, policy, work, payload associations | producer owns scoped slots and rebuild count |
| Tiles::seed_forget_removed, seed_ignore_alpha, seed_ignore_blend, seed_layer_depth, seed_unscoped, seed_retain_slots, seed_rebuild_all | policy flags and depth request | producer and sprite backend |
| Producer for Tiles and PictureTiles, register, sync, draw, report | policy, plan, sprite, renderer requests | K selects registration and record deltas, renderer owns draw and report |
| ReportIndex, ChunkReport {owner, chunk, rect, tiles}, chunk_report | payload map and report | K groups in encounter order, host lends opaque payload and owner identities |
| Tiles::of, of_with, PictureTiles, drawing, tiles | kept, picture handle and typed look projection | producer owns waiting and frame selection, shelf owns textures |
| PictureTiles::seed_picture_scan, picture_work, seed_cells_unchecked, Producer::forget_view, layer | sprite backend requests, policy | backend owns pending payload visits and borrowed bytes |
| fixture::main, picture_wait_wasm::picture_arrived | fixture and arrival drivers | examples invoke game, renderer and host |

## Reproduction

Set RUST_TREE, LASER, LASER_LEAN_CHECK, CARGO_TARGET_DIR and LASER_CACHE_DIR.
Run `./check.sh` to rebuild evidence. The named benchmark for `./check.sh bench`
alternates optimized Rust and native K one-way crossing decisions, compares
checksums and prints paired elapsed nanoseconds and memory. Use the paired
median as a descriptive baseline only.
