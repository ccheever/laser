# game/id-pass in Laser K

Experimental interface at Exact3 fa6a2bcc. Run ./check.sh in this directory for verification and ./check.sh bench for paired samples. See coverage.csv for implemented paths. The table names the implementation or the remaining Rust boundary for each public item. A failed call discards unpublished scratch. Ordinary refusals retain their reported progress.

## Ownership

- **encoding** K validates and packs raw words. Error tags retain the offending payload.
- **table** K controls disjoint ranges, allocation cursors and record lookup. Foreign strings and owners cross as borrowed values.
- **buffer** K validates sizes, reads pixels and accumulates bounds and ordered counts. The caller holds the report and readback.
- **geometry** K validates meshes, transforms vertices, rasterizes depth and mask coverage and emits the complete wire command stream. Device resources stay with the executor.
- **gpu_frame** K builds the five Device commands and selects the insertion point for opaque caller commands.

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
| table | ProducerIdTable::register | idp_index_room and idp_insert, which calls idp_table_add and idp_index |
| table | ProducerIdTable::get | idp_get |
| table | ProducerIdTable::has_translucent | idp_predicate with a host predicate completion |
| buffer | OwnerRef | borrowed discriminant, two words and key loan |
| buffer | OwnerRef::matches | idp_matches |
| buffer | PickHit | idp_pick returns record index. Rust clones public fields |
| buffer | ExactCoverage | idp_scan and idp_order use six u64 words per bin |
| buffer | ExactVisibility | idp_audit and idp_visibility with typed report loans |
| buffer | IdBuffer | host pixel loan and IdpImage |
| buffer | IdBuffer::from_rgba8 | idp_image and idp_size |
| buffer | IdBuffer::from_strided | idp_image, idp_window, idp_unpack |
| buffer | IdBuffer::from_readback | idp_readback, idp_image and idp_size |
| buffer | IdBuffer::dimensions | IdpImage.area |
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
| geometry | build_geometry_id_frame | idp_layout, idp_scene_credit, idp_stage, idp_descriptor and idp_scene_wire |
| geometry | build_geometry_id_frame_with_shader | same plan plus idp_header, idp_uniform and idp_bytes |
| geometry | rasterize_geometry_id | idp_rasterize_geometry_id |
| geometry | audit_geometry_visibility | two idp_rasterize_geometry_id passes plus masked idp_scan and idp_visibility |
| gpu_frame | IdTargetSpec | IdpTargetSpec and packed device handles |
| gpu_frame | build_id_readback_frame | idp_envelope and idp_build_id_readback_frame |

## Reproduction

Set `LASER`, `LASER_LEAN_CHECK`, `LASER_CACHE_DIR` and `CARGO_TARGET_DIR` to the compiler, checker and writable cache and build directories. Set `RUST_TREE` to the pinned Exact3 root for the checks and timing run. The harness resolves revisions from the environment, then the coordinator’s pin files or Git. It links the Rust oracle against the artifacts reported by the current Cargo build. For an archive outside that environment set `LASER_PIN` and `RUST_PIN` to the build commits. It verifies `rustc --version` against 1.100.1. The harness also records the executable hash. Use the workspace Rust toolchain, cached Cargo dependencies, Python 3, Node, clang and ar. On macOS the harness checks the inherited or active SDK for compatibility with the pinned linker, then looks for a compatible installed SDK if needed.

- `./check.sh build` joins the committed files listed in `modules`, verifies both targets with Lean and builds the native ABI and freestanding Wasm without reading Rust.
- `./check.sh` runs the stock crate tests, records Rust vectors, checks optimized, sanitizer and Pilot results, runs Wasm and rejects seeded mutations. It runs the original tests and one dependent in a separate Cargo workspace under `$CARGO_TARGET_DIR/exact3/id-pass`. It checks the regenerated Rust vectors against the committed fixture and writes `evidence.json` and `vectors.txt` under `$CARGO_TARGET_DIR/exact3/id-pass`. The tracked files are read-only inputs.
- `./check.sh replay` replays the committed vectors and private checks in all three native arms. For the changed file the command was `kmutate gpu_frame.lsrk --root . --max 40 --jobs 2 --fast "K_FOCUS=1 ./check.sh mutant" --run "./check.sh mutant"`. The fast stage selects that file’s cases. The second stage checks all committed cases. `oracle/sweep.json` records current input hashes. The remaining rows of `oracle/kmutate.tsv` carry their own historical pins. See `mutation-survivors.tsv` for equivalences.
- `./check.sh bench` checks paired checksums and writes timing and process memory samples to `$CARGO_TARGET_DIR/exact3/id-pass/bench.txt`.

The oracle contains 1,477 source lines and the adapter contains 979 more, counting Python, Rust, JavaScript and K under `oracle/`. These counts exclude fixtures, logs, generated bindings and vendor snapshots. None of this scaffolding contributes to the port.

The overlay checks the original tests byte for byte and records successful K calls by test thread and function. The test rows describe native execution. A trace shows which cases reached K and which functions ran across each suite. It cannot establish that every assertion depends on K. See `research.md` for the scope of the standalone comparisons and the mixed services.

The comparisons use pixels, wire bytes, indices and refusal tags. Nonfinite geometry is checked by rejection or projection status. No arithmetic NaN payload serves as an expected result.

## Recorded scope

K keeps the image descriptor, walks report lists with 64-bit cursors, publishes radix entries and compacts active meshes in submission order. The readback builder emits a fixed five-command envelope. Device decodes that envelope and the adapter transfers the caller’s typed commands at the K-selected insertion point. Payload ownership passes through unchanged. Two CPU replays check the Device cases even without a hardware adapter.

Laser `3214567e49a7c269f30b969994aa3e2fde1541a2`, `rustc 1.100.1 (20ddd0171 2026-11-25)` and Exact3 `fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f` ran on macOS-27.2.1-arm64-arm-64bit. All 169 comparisons ran on optimized native, ASan/UBSan, Pilot and Node Wasm. The generated native comparison checked 5,000,000 input/function pairs.

The native harness requires 130 test and function pairs in `oracle/adapter/calls.json`. The original tests reached 39 of 62 local exports. Supplemental checks and examples exercise the remainder. The harness corrupts 7 individual results and checks the observable failure. The audit response is in [AUDIT-RESPONSE.md](AUDIT-RESPONSE.md).

The following files retain a Rust boundary.

- `src/buffer.rs` — K retains image dimensions, validates pitch and chooses windows, advances 64-bit report cursors, merges owners and resolves bins. Rust loans RGBA windows, decodes Owner and returns public records. Bin storage is still limited to a u32 slice.
- `src/geometry.rs` — K validates and rasterizes scenes, plans the full draw list, compacts active meshes and emits GPU wire bytes. Rust lends meshes, guards very large buffers, copies the upload arguments and calls Device decode for the public Frame.
- `src/lib.rs` — The unchanged Rust module forwards the public API. The check verifies all exported names and defining modules. No implementation body.
- `src/table.rs` — K registers the owner, writes its key and row, publishes radix pages and advances storage counts in one call. Rust still holds borrowed public IdRecord values and calls an open Owner predicate. Key and name pools remain u32 bounded.

### Return paths

The harness checks the generated consumers against the reviewed sources in `oracle/adapter/consumers.json`. The source checks rejected both restoring the stock body and retaining the K call before returning the stock body in 19 changed methods with matching Rust names and occurrence counts. These variants stop before Rust typechecking. Extra helpers and methods with changed multiplicity have no individual stock substitution. The complete generated modules are still checked.

In a fresh test process for each of 62 local bindings reached by the original and supplemental test binaries, the wrapper calls K, traces success and replaces the returned value with an error. Each run must fail the selected test with that error. The separate value controls alter successful results and check specific Rust assertions. The evidence lists these three checks separately.
