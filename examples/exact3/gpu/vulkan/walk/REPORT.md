# Vulkan walk audit

1. Laser 3214567e and rustc 1.100.1 passed the full check. Lean approved 38/44 present, 181/246 joined and 374/453 Wasm test sites. The overlapping builds have 6, 65 and 79 residual sites respectively.
2. The checker runs from a Git archive on macOS arm64. It keeps the Cargo library separate from the instrumented test modules and puts generated evidence under CARGO_TARGET_DIR. Linux x86-64 execution remains unverified.
3. With RUST_TREE unset, the K-only build passed 12 present tests over 85 vectors and 44 walk tests over 437 vectors on each of optimized native, checked sanitizers and Pilot. Wasm passed the 44 walk tests.
4. The same 12 unmodified presentation tests passed stock and adapted. All five individual Rust fallbacks and all five corrupted K results were detected. No integrated rung 3 claim is made.
5. The six assigned test files have 3,064 lines. Rung 2 has two replayed files (1,061 lines) and four partial files (2,003 lines). Rungs 0, 1 only, 3 and 4 have zero rows. The check verifies filenames, line counts, uniqueness and the running compilers.
6. Three additional tests passed against both stock and adapted modules. They check recovery refusal order, acquisition panic text and state, and ordered fault replies across chunks. All 48 Wasm boundary checks passed.
7. The changed row adapter refused 39/40 mutations at the fast stage. One equivalent change to unread metadata is documented in mutation-survivors.tsv. Nine targeted owner faults failed named assertions. The unchanged present campaign retains its 40/40 result at 2f0700f0.

The four model profiles covered 197,378 prefixes, 1,413 compound calls
and 20 witness paths. The selected K operations matched 883,076 times.
The driver guard and probe, simulated-signal control and seven-step
withheld worker replay passed. The checker detected all six model
bypasses, the worker bypass and the three present bypasses. The present
results overlap that group's evidence. The walk owns no production K.

The [research notes](research.md) describe three seven-pair benchmark
runs. All checksums matched. The latest median per million classifications
was 1,926,709 ns K and 767,209 ns Rust with 2,162,688 bytes peak RSS for
both. The K adapter was slower in all three runs.

## Blockers

Darwin lists zero native surface tests. Physical image order, handle
and fence lifetimes, worker teardown, settle failure and physical seed
outcomes need supported Vulkan WSI. The planned gv_surface_step and
gv_queue_recover operations are still missing from their owners.
The lead owns the combined overlay and the Vulkan gpu-census dependent
is Linux-only. The four partial file sizes do not measure ported lines.
