# game/id-pass in Laser K

Experimental interface at Exact3 fa6a2bcc. Run ./check.sh in this directory for verification and ./check.sh bench for paired samples. See coverage.csv for implemented paths. The table names the implementation or the remaining Rust boundary for each public item. A failed call discards unpublished scratch. Ordinary refusals retain their reported progress.

## Ownership

- **encoding** K validates and packs raw words. Error tags retain the offending payload.
- **table** K controls disjoint ranges, allocation cursors and record lookup. Foreign strings and owners cross as borrowed values.
- **buffer** K validates sizes, reads pixels and accumulates bounds and ordered counts. The caller holds the report and readback.
- **geometry** K validates meshes, transforms vertices, rasterizes depth and mask coverage and emits the complete wire command stream. Device resources stay with the executor.
- **gpu_frame** K writes all readback command descriptors and the checksum into a caller-sized device wire frame. The device codec marshals opaque caller commands and the result.

## Interface

The owner of each row is specified by its module above. Public fields and cases travel with the enclosing type. Rust reexports share the original row.

| Module | Rust item | K name or boundary |
|---|---|---|
| encoding | MAX_OBJECT_ID | idp_max_object_id |
| encoding | IdError | IdpError, idp_scene_error, idp_geometry_message and other tagged errors with borrowed payloads |
| encoding | encode_id | idp_encode_id |
| encoding | decode_id | idp_decode_id |
| table | IdRecord | idp_record uses four u32 words and canonical key bytes. Rust retains the public record |
| table | ProducerIdTable | K ranges, a sparse three-level radix index, records and key bytes in host allocation |
| table | ProducerIdTable::new | idp_table_new with empty host loans |
| table | ProducerIdTable::reserve_producer | idp_table_reserve |
| table | ProducerIdTable::register | idp_table_add, idp_record, idp_index_credit and idp_index |
| table | ProducerIdTable::get | idp_get |
| table | ProducerIdTable::has_translucent | idp_predicate with a host predicate completion |
| buffer | OwnerRef | borrowed discriminant, two words and key loan |
| buffer | OwnerRef::matches | idp_matches |
| buffer | PickHit | idp_pick returns record index. Rust clones public fields |
| buffer | ExactCoverage | idp_scan and idp_order use six u64 words per bin |
| buffer | ExactVisibility | idp_audit and idp_visibility with typed report loans |
| buffer | IdBuffer | host pixel loan and IdpSize |
| buffer | IdBuffer::from_rgba8 | idp_size |
| buffer | IdBuffer::from_strided | idp_size, idp_window, idp_unpack |
| buffer | IdBuffer::from_readback | idp_readback and idp_size |
| buffer | IdBuffer::dimensions | host width and height |
| buffer | IdBuffer::pick | idp_window and idp_pick |
| buffer | IdBuffer::pick_region | idp_scan or windowed idp_scan_at, then idp_order |
| buffer | IdBuffer::coverage | idp_scan or windowed idp_scan_at, then idp_order |
| buffer | audit_visibility | idp_viewport, idp_rect, idp_scan or idp_scan_at, idp_visibility and idp_audit with indexed host report loans |
| geometry | IdVertex | five f32 words, idp_project |
| geometry | IdAlphaMask | IdpMask and alpha byte loan |
| geometry | IdDrawItem | IdpDraw with matrix, vertex and index loans |
| geometry | IdScene | host list of item loans |
| geometry | IdScene::validate | idp_validate per item, host dimensions |
| geometry | ID_GEOMETRY_WGSL | idp_id_geometry_wgsl |
| geometry | geometry_id_selection | idp_geometry_id_selection |
| geometry | geometry_id_vertex_layouts | idp_geometry_id_vertex_layouts |
| geometry | build_geometry_id_frame | idp_scene_credit, idp_stage, idp_descriptor and idp_scene_wire |
| geometry | build_geometry_id_frame_with_shader | same plan plus idp_header, idp_uniform and idp_bytes |
| geometry | rasterize_geometry_id | idp_rasterize_geometry_id |
| geometry | audit_geometry_visibility | two idp_rasterize_geometry_id passes plus masked idp_scan and idp_visibility |
| gpu_frame | IdTargetSpec | IdpTargetSpec and packed device handles |
| gpu_frame | build_id_readback_frame | idp_build_id_readback_frame |

## Reproduction

Set `LASER`, `LASER_LEAN_CHECK`, `LASER_CACHE_DIR` and `CARGO_TARGET_DIR` to the compiler, checker and writable cache and build directories. Set `RUST_TREE` to the pinned Exact3 root for the checks and timing run. The harness resolves revisions from the environment, then the coordinator’s pin files or Git. It links the Rust oracle against the artifacts reported by the current Cargo build. For an archive outside that environment set `LASER_PIN` and `RUST_PIN` to the build commits. It verifies `rustc --version` against 1.100.1. The harness also records the executable hash. Use the workspace Rust toolchain, cached Cargo dependencies, Python 3, Node, clang and ar. On macOS the harness checks the inherited or active SDK for compatibility with the pinned linker, then looks for a compatible installed SDK if needed.

- `./check.sh build` joins the committed files listed in `modules`, verifies both targets with Lean and builds the native ABI and freestanding Wasm without reading Rust.
- `./check.sh` runs the stock crate tests, records Rust vectors, checks optimized, sanitizer and Pilot results, runs Wasm and rejects seeded mutations. It runs the original tests and one dependent in a separate Cargo workspace under `$CARGO_TARGET_DIR/exact3/id-pass`. It checks the regenerated Rust vectors against the committed fixture and writes `evidence.json` and `vectors.txt` under `$CARGO_TARGET_DIR/exact3/id-pass`. The tracked files are read-only inputs.
- `./check.sh replay` replays the committed vectors and private checks in all three native arms. The per-file sample uses `kmutate FILE.lsrk --root . --max 40 --seed 1 --run "unset SDKROOT && ./check.sh mutant"` on each top-level implementation file. The mutant command joins the copied modules, runs every committed vector and private case, and fails on the first mismatch. See `oracle/kmutate.tsv` and `mutation-survivors.tsv`.
- `./check.sh bench` checks paired checksums and writes timing and process memory samples to `$CARGO_TARGET_DIR/exact3/id-pass/bench.txt`.

The oracle contains 1,280 source lines and the adapter contains 794 more, counting Python, Rust, JavaScript and K under `oracle/`. These counts exclude fixtures, logs, generated bindings and vendor snapshots. None of this scaffolding contributes to the port.

The overlay checks the original tests byte for byte and records successful K calls by test thread and function. The test rows describe native execution. A trace shows which cases reached K and which functions ran across each suite. It cannot establish that every assertion depends on K. See `research.md` for the scope of the standalone comparisons and the mixed services.

The comparisons use pixels, wire bytes, indices and refusal tags. Nonfinite geometry is checked by rejection or projection status. No arithmetic NaN payload serves as an expected result.

## Recorded scope

Two additional cases borrow the exact device-test inputs and assertions from the pinned tree. The Rust and K paths compare complete command bytes and CPU readbacks. Both run even without a hardware adapter. A windowed readback also crosses a row boundary and a 1 MiB loan boundary. Synthetic offsets exercise indices beyond 32 bits without allocating a multi-gigabyte image. Of 57 local exports, 42 were observed directly in the original crate tests. Supplemental cases and examples exercise all remaining exports. The traces are recorded separately.

Verified with Laser `9d7587d8ff26367b49c573e7b913cfbdd79e2d64`, `rustc 1.100.1 (20ddd0171 2026-11-25)` and Exact3 `fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f` on macOS-27.2.1-arm64-arm-64bit. The native harness requires 138 distinct test and entry pairs from `oracle/adapter/calls.json`. The result controls in `evidence.json` must pass with the normal K binding and fail with a corrupted return value. See [the audit response](AUDIT-RESPONSE.md) for the probes and remaining limits.

The following files have partial coverage.

- `src/buffer.rs` — K computes readback windows with 64-bit offsets, indexes pixels, merges owners, sorts bins and resolves reports. Rust stores dimensions, lends backing buffers, copies typed results and rejects report lists longer than u32::MAX. K caps six-word bin storage at 715,827,882 records.
- `src/geometry.rs` — K validates and projects including infinite positive w, rasterizes, selects target draws and emits GPU wire bytes. Rust iterates typed draws, guards large meshes and image loans, and calls Device decode for the public Frame.
- `src/gpu_frame.rs` — K constructs the v5 frame including commands and checksum. Rust Device encodes the incoming commands and decodes the result, with a u32 wire and payload limit.
- `src/table.rs` — K owns reservations, cursors, canonical keys, sparse radix index and predicate requests. Rust retains public IdRecords, backing storage and predicate callbacks, and refuses strings and aggregate key storage beyond the u32 loan limit.
