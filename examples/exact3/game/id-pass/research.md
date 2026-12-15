# Readback, picking and geometry

## Results

All 133 differential vectors and 20 private checks passed on optimized native, combined ASan/UBSan, Pilot and Node Wasm. The harness rejected 24 manually seeded mutations. A separate kmutate run rejected 277 of 280 changes, sampling up to 40 per implementation file. Build failures count as rejections. The 3 equivalent changes are explained in `mutation-survivors.tsv`. See `oracle/kmutate.tsv` for every sampled change.

Lean verification passed with 420/821 approved and 401 residual sites on native64 and 420/821 approved and 401 residual sites on wasm32 for the production unit in `modules`. The standalone build passed with RUST_TREE unset.

The reference and integrated id-pass suites each passed 8 tests. The integrated suite recorded 8 named test threads and 40 distinct observed K functions. The playtest suite passed 19 tests with 3 named K callers. The function and thread lists in evidence.json are independent. Neither tracing nor seeded mutations establish exhaustive branch coverage.

## State and execution

K accepts fresh loans. Five words represent a range and four describe a record with variable-length canonical key bytes. K commits lengths only after validation. Linear lookup in this flat substitute for KeyMap may cost more on large tables. The Rust boundary reserves storage, retains public records and borrowed strings, and invokes the caller’s translucent predicate. K chooses the record and report slots, computes ordered coverage, and returns error tags with payload indices. A loan cannot exceed u32 elements.

K performs projection, perspective-correct alpha sampling, reversed-depth tests and inclusive ties. It builds the device wire v5 readback and geometry frames, including commands, handles, uploads and checksums. The constant descriptor fields in descriptors.lsrk came from one-time inspection of Rust device wire examples. Runtime K writes lengths, relocations, data and digests. Nothing extracts a table from Rust at build time. Device wire helpers use base snapshot 004 for FNV. Rust lends meshes and marshals typed device values with encode and decode. Render Core supplies report data. The local scene, report cursor, mesh and mask records bridge the upstream type differences.

Vectors compare all bytes of eight geometry frames, including empty, masked, multiple draw, wrapped-handle, source and baked cases. Readback has its own wire comparison. Image checks use whole-buffer digests and include tiny-w rejection. Rust integration covers report traversal and GPU round trips. A device test can return early if no device is available, so physical GPU execution is unconfirmed. Version changes to the device layout require rerunning the byte comparisons.

An early combined geometry helper failed the Wasm Lean gate. Splitting the work and checking the upload lengths allowed certification. A checked u64 product can call an unavailable __multi3 on Wasm. The stride check uses two limbs. Branch-sensitive f32 operations use typed locals.

Tests compare padded rows and cover validation order from object ID through mask size. Table publication is transactional at the u32 storage limit. Additional K guards cover command and upload sizing, mask extent and overflow of wire credit. Storage beyond the K slice limit is refused even where a 64-bit Rust allocation might have succeeded.

## Reproduction limits

The dependency snapshots come from integration d45a2a5d. Only selected definitions are joined. The portable build needs record arguments, nested values or floats beyond the integer-only import surface. The source audit checks the actual joins for duplicate and unresolved declarations, dynamic byte comparisons, i64 slices and large fixed locals. The Wasm linker reserves a 1 MiB stack. This check cannot bound all transitive stack use. The native host supplies storage and typed services. A portable build does not run the entire host stack.

## Paired baseline

In 11 paired runs of 100,000 encode_id calls, Rust took a median 55,209 ns and K including the ABI took 90,167 ns (1.63 times Rust). Every checksum matched. Maximum resident size was 1,966,080 bytes for the shared process. This scalar measurement cannot isolate each arm’s memory cost or predict end-to-end throughput. See oracle/bench.txt for raw samples.
