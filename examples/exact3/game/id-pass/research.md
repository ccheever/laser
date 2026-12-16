# Readback, picking and geometry

## Results

All 134 differential vectors and 35 private checks passed on optimized native, combined ASan/UBSan, Pilot and Node Wasm. The version 2 test report must include exactly the expected suite and cases with their individual statuses. The harness rejected 34 manually seeded mutations. The per-file kmutate runs rejected 335 of 347 changes (267 on `3214567e`, 80 on `9d7587d8`). See `oracle/kmutate.tsv` for the compiler on each row and `mutation-survivors.tsv` for the 12 survivors, including any contract changes outside valid caller inputs.

Lean approved 461/923 sites on each of native64 and wasm32. The remaining 462 retain runtime checks. Both production targets built with RUST_TREE and KPORT unset.

The reference and integrated id-pass suites each passed 8 tests. The integrated suite recorded 8 named test threads and 39 distinct K functions. The playtest suite passed 19 tests with 3 named K callers. There were 5,000,000 generated comparisons across 5 families. The checked run used Laser `3214567e`.

The round 2 direct ABI checks supply inconsistent embedded lengths and inspect wrapped handles. Two separate copies of the GPU tests simulate device failure to verify which calls are still required before the device boundary.

## State and execution

K keeps the image descriptor, walks report lists with 64-bit cursors, publishes radix entries and compacts active meshes in submission order. The readback builder emits a fixed five-command envelope. Device decodes that envelope and the adapter transfers the caller’s typed commands at the K-selected insertion point. Payload ownership passes through unchanged. Two CPU replays check the Device cases even without a hardware adapter.

The fixed 170-byte envelope avoids encoding the caller’s possibly large command list and payload. A million generated cases compare both the original wire builder and the integrated typed splice against the pinned Device frame, including empty inputs, extra commands and varied bytes. The CPU controls check command position and payload allocation identity. Synthetic report cursors cross 2³² and a padded source uses a 2³²-byte stride without a multi-gigabyte allocation.

K accepts fresh loans. Five words represent a range and four describe a record with variable-length canonical key bytes. K commits lengths only after validation. K indexes the three bytes of an ID through up to three 256-word pages. The caller lends three spare pages. K reports the used prefix after insertion. Scans update one six-word bin per slot. Terminal reduction compacts active bins, heap-sorts by owner, merges matching keys and optionally heap-sorts by descending count with an owner tie break. For P pixels and N registrations this costs O(P + N log N) with fixed-length keys. Variable-length keys also incur the compared prefix length. The Rust boundary reserves storage, retains public records and borrowed strings, and invokes the caller’s translucent predicate. K chooses the record and report slots, computes ordered coverage, and returns error tags with payload indices. A loan cannot exceed u32 elements.

K performs projection, perspective-correct alpha sampling, reversed-depth tests and inclusive ties. It builds the device wire v5 readback and geometry frames, including commands, handles, uploads and checksums. The constant descriptor fields in descriptors.lsrk came from one-time inspection of Rust device wire examples. Runtime K writes lengths, relocations, data and digests. Nothing extracts a table from Rust at build time. Device wire helpers use base snapshot 007 for FNV. Rust lends meshes and marshals typed device values with encode and decode. Render Core supplies report data. The local scene, report cursor, mesh and mask records bridge the upstream type differences.

Vectors compare all bytes of eight geometry frames, including empty, masked, multiple draw, wrapped-handle, source and baked cases. Readback has its own wire comparison. Image checks use whole-buffer digests and include tiny-w rejection. Rust integration covers report traversal and GPU round trips. A missing device requires a separate failed WgpuDevice probe and a recorded omission. The local GPU test reached K and passed its readback assertion. Version changes to the device layout require rerunning the byte comparisons.

An early combined geometry helper failed the Wasm Lean gate. Splitting the work and checking the upload lengths allowed certification. The earlier compiler could lower a checked u64 product to an unavailable __multi3 on Wasm. The stride check uses two limbs. Branch-sensitive f32 operations use typed locals.

Tests compare padded rows and cover validation order from object ID through mask size. Table publication is transactional at the u32 storage limit. Additional K guards cover command and upload sizing, mask extent and overflow of wire credit. The table, report, wire and geometry limits are listed in the coverage file.

## Audit boundaries

- `src/buffer.rs` — K retains image dimensions, validates pitch and chooses windows, advances 64-bit report cursors, merges owners and resolves bins. Rust loans RGBA windows, decodes Owner and returns public records. Bin storage is still limited to a u32 slice.
- `src/geometry.rs` — K validates and rasterizes scenes, plans the full draw list, compacts active meshes and emits GPU wire bytes. Rust lends meshes, guards very large buffers, copies the upload arguments and calls Device decode for the public Frame.
- `src/lib.rs` — The unchanged Rust module forwards the public API. The check verifies all exported names and defining modules. No implementation body.
- `src/table.rs` — K registers the owner, writes its key and row, publishes radix pages and advances storage counts in one call. Rust still holds borrowed public IdRecord values and calls an open Owner predicate. Key and name pools remain u32 bounded.

See [AUDIT-RESPONSE.md](AUDIT-RESPONSE.md) for earlier failure reproductions and regression checks.

## Reproduction limits

The original dependency copies came from integration d45a2a5d. Base files were compared with snapshot 007. Only selected definitions are joined. The portable build needs record arguments, nested values or floats beyond the integer-only import surface. The source audit checks the actual joins for duplicate and unresolved declarations, dynamic byte comparisons, i64 slices and large fixed locals. The Wasm linker reserves a 1 MiB stack. This check cannot bound all transitive stack use. The native host supplies storage and typed services. A portable build does not run the entire host stack.

## Paired baseline

In 11 paired runs of 100,000 `idp_encode_id` calls, the Rust median was 156,041 ns. K including the ABI took 213,916 ns (1.37 times Rust). Every checksum matched. Maximum resident size was 1,966,080 bytes for the combined process. The samples are in `oracle/bench.txt`. The machine was shared, so small timing differences are inconclusive.

A 256×256 region scan includes lookup, bin creation and ordering. Rust also materializes the public result vector. K returns bins. Registration and the comparisons are outside these timings.

| IDs | Owners | Rust ns | K ns |
|---:|---:|---:|---:|
| 1 | 1 | 1363000 | 329167 |
| 16 | 16 | 1988792 | 309834 |
| 256 | 256 | 3815375 | 316417 |
| 1000 | 1000 | 5046375 | 538333 |
| 4096 | 4096 | 7413334 | 1799000 |
| 1000 | 37 | 4222791 | 477042 |
