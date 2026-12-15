# Readback, picking and geometry

## Results

All 134 differential vectors and 26 private checks passed on optimized native, combined ASan/UBSan, Pilot and Node Wasm. The harness rejected 26 manually seeded mutations. A separate kmutate run rejected 277 of 280 changes, sampling up to 40 per implementation file. Build failures count as rejections. The 3 equivalent changes are explained in `mutation-survivors.tsv`. See `oracle/kmutate.tsv` for every sampled change.

Lean verification passed with 441/895 approved and 454 residual sites on native64 and 441/895 approved and 454 residual sites on wasm32 for the production unit in `modules`. The standalone build passed with RUST_TREE unset.

The reference and integrated id-pass suites each passed 8 tests. The integrated suite recorded 8 named test threads and 42 distinct observed K functions. The playtest suite passed 19 tests with 3 named K callers. The per-test contract requires 138 distinct test and entry pairs. The deliberate return-value corruptions are recorded separately. Neither tracing nor seeded mutations establish exhaustive branch coverage.

## State and execution

K accepts fresh loans. Five words represent a range and four describe a record with variable-length canonical key bytes. K commits lengths only after validation. K indexes the three bytes of an ID through up to three 256-word pages. It asks for missing pages before inserting the record slot. Scans update one six-word bin per slot. Terminal reduction compacts active bins, heap-sorts by owner, merges matching keys and optionally heap-sorts by descending count with an owner tie break. For P pixels and N registrations this costs O(P + N log N) with fixed-length keys. Variable-length keys also incur the compared prefix length. The Rust boundary reserves storage, retains public records and borrowed strings, and invokes the caller’s translucent predicate. K chooses the record and report slots, computes ordered coverage, and returns error tags with payload indices. A loan cannot exceed u32 elements.

K performs projection, perspective-correct alpha sampling, reversed-depth tests and inclusive ties. It builds the device wire v5 readback and geometry frames, including commands, handles, uploads and checksums. The constant descriptor fields in descriptors.lsrk came from one-time inspection of Rust device wire examples. Runtime K writes lengths, relocations, data and digests. Nothing extracts a table from Rust at build time. Device wire helpers use base snapshot 006 for FNV. Rust lends meshes and marshals typed device values with encode and decode. Render Core supplies report data. The local scene, report cursor, mesh and mask records bridge the upstream type differences.

Vectors compare all bytes of eight geometry frames, including empty, masked, multiple draw, wrapped-handle, source and baked cases. Readback has its own wire comparison. Image checks use whole-buffer digests and include tiny-w rejection. Rust integration covers report traversal and GPU round trips. A missing device requires a separate failed WgpuDevice probe and a recorded omission. The local GPU test reached K and passed its readback assertion. Version changes to the device layout require rerunning the byte comparisons.

An early combined geometry helper failed the Wasm Lean gate. Splitting the work and checking the upload lengths allowed certification. The earlier compiler could lower a checked u64 product to an unavailable __multi3 on Wasm. The stride check uses two limbs. Branch-sensitive f32 operations use typed locals.

Tests compare padded rows and cover validation order from object ID through mask size. Table publication is transactional at the u32 storage limit. Additional K guards cover command and upload sizing, mask extent and overflow of wire credit. Storage beyond the K slice limit is refused even where a 64-bit Rust allocation might have succeeded.

## Audit boundaries

K indexes pixels, scans per slot, merges owners, heapsorts and resolves reports. Rust retains dimensions, lends and materializes buffers and rejects readback loans above u32::MAX and oversized reports. K validates and projects including infinite positive w, rasterizes, selects target draws and emits GPU wire bytes. Rust iterates typed draws, guards large meshes and image loans, and calls Device decode for the public Frame. K constructs the v5 frame including commands and checksum. Rust Device encodes the incoming commands and decodes the result, with a u32 wire and payload limit. K owns reservations, cursors, canonical keys, sparse radix index and predicate requests. Rust retains public IdRecords, backing storage and predicate callbacks, and refuses strings and aggregate key storage beyond the u32 loan limit.

See [AUDIT-RESPONSE.md](AUDIT-RESPONSE.md) for failure reproductions and their regression checks.

## Reproduction limits

The original dependency copies came from integration d45a2a5d. Base files were compared with snapshot 006 at f871cbfb9. Only selected definitions are joined. The portable build needs record arguments, nested values or floats beyond the integer-only import surface. The source audit checks the actual joins for duplicate and unresolved declarations, dynamic byte comparisons, i64 slices and large fixed locals. The Wasm linker reserves a 1 MiB stack. This check cannot bound all transitive stack use. The native host supplies storage and typed services. A portable build does not run the entire host stack.

## Paired baseline

In 11 paired runs of 100,000 encode_id calls, Rust took a median 55,167 ns and K including the ABI took 88,667 ns (1.61 times Rust). Every checksum matched. Maximum resident size was 1,949,696 bytes for the shared process. This scalar measurement cannot isolate each arm’s memory cost or predict end-to-end throughput. See oracle/bench.txt for raw samples.

The generated comparison measured a 256×256 pick region with 1,000 distinct IDs. Timings include pixel lookup, bin creation and ordering. Rust also materializes its public result vector, while K returns bins. Registration and the byte-for-byte comparisons are outside the timer. These single samples on a shared machine describe scaling only.

| IDs | Owners | Rust ns | K ns |
|---:|---:|---:|---:|
| 1 | 1 | 1321583 | 289250 |
| 16 | 16 | 1877917 | 260792 |
| 256 | 256 | 12180667 | 1120333 |
| 1000 | 1000 | 5174250 | 621417 |
| 4096 | 4096 | 6625209 | 1566250 |
| 1000 | 37 | 3780292 | 408500 |
