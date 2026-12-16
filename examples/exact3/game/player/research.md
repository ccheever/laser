# Playback and realtime handoff

## Results

All 166 differential vectors and 25 private checks passed on optimized native, combined ASan/UBSan, Pilot and Node Wasm. The version 2 test report must include exactly the expected suite and cases with their individual statuses. The harness rejected 32 manually seeded mutations. The per-file kmutate runs rejected 199 of 212 changes (181 on `3214567e`, 31 on `9d7587d8`). See `oracle/kmutate.tsv` for the compiler on each row and `mutation-survivors.tsv` for the 13 survivors, including any contract changes outside valid caller inputs.

Lean approved 258/392 sites on each of native64 and wasm32. The remaining 134 retain runtime checks. Both production targets built with RUST_TREE and KPORT unset.

The reference and integrated audio-player suites each passed 32 tests. The integrated suite recorded 32 named test threads and 96 distinct K functions. The web-sounding suite passed 17 tests with 5 named K callers. There were 4,000,000 generated comparisons across 4 families. The checked run used Laser `3214567e`.

Realtime callbacks use u64 totals and send bounded loans into K. The direct checks cover arithmetic beyond two 32-bit windows. They do not allocate that much memory. Player::render outside the realtime callback still uses a single sample loan.

## State and execution

K writes and retrieves realtime packets in one initialized store, enqueues packed batches, moves the sample FIFO and applies the fade before advancing the clock. The combined Audio and Player module also builds for Wasm. Host code binds the scheduler, stream factory, mutexes, atomics and typed storage.

A short packet loan leaves metadata untouched. Boundary checks cover the last 65,536-byte slot, capacity, one byte short, invalid offsets and count saturation. A completed mix passes one destination loan to K for sample publication, fade and tick accounting. Compaction reuses the same K function for music and effects. The four generated families cover the original batch and bank operations. They do not establish full generated coverage of the host APIs.

K owns clock, reserve decisions, ledgers and receipt requests, skip credit, tick advancement, fades, gain and PCM output. The integrated build joins the vendored Audio bank, wire decoder, scheduler inputs, mixer and ledger with the player. The same combined unit builds for Wasm. Its native Rust binding uses Audio’s const_eval_select bridge for two const functions, with RUSTC_BOOTSTRAP scoped to laser_k. The caller supplies typed buffers and dispatches requests. Music supplies tick sizing and mixing in K. The MusicScheduler object, factory, sound events, bank handles, device callback, mutexes, Arc and atomics are Rust services.

BatchQueue holds densely packed ranges. The realtime queue reserves 65,536 bytes per slot at open, up to 2 MiB for 32 slots. The original Rust starts each slot with 4,096 bytes and may grow it on submit. The extra initial footprint lets K move bytes without per-packet allocation. The public realtime allocation tests and interleaved/planar comparisons run in the overlay.

The digest join previously omitted gd_utf8, making public string helpers unsafe to use with the old compiler. The build selects the unchanged helpers from Data and base snapshot 007. Five Rust comparisons cover the two inputs to gd_variant_fingerprint, including walk::fast and malformed UTF-8 in either position. Additional cases cover command counts through the 1,024-command boundary, inconsistent length claims, clock values above 2^53, shrink refusal, gain, generation and channel layout. The standalone player vectors use explicit mixer completions. The actual Audio mixer, Music and scripted stream run in native integration. The joined Wasm build was compiled, while the Wasm vector run exercises the player unit. The fast clock negative control is outside the default feature run.

The handoff rejects an empty or oversized packet before a full queue. Tests include a saturated drop counter and a zero-credit skip. Stereo counts, reservations and decoder row counts have boundary cases that require no large allocation. K returns a refusal before an oversized reservation reaches the host.

## Audit boundaries

- `src/handoff.rs` — K admits, copies and publishes each batch in one call, drains packets, supplies payloads and drives music requests. Rust owns Arc and Mutex, resizes loans, invokes scheduler and stream factory callbacks and binds u32 music slices.
- `src/lib.rs` — K moves the sample FIFO, appends and fades a batch, advances the clock and counts, and drives playback, bank decoding and ledger requests. Rust retains typed Audio handles, owned ledger keys and backing allocations. Individual output slices are u32 bounded.
- `src/output.rs` — K writes and reads the flat realtime packet store, owns generation, admission, draining, pause, stereo order, 64-bit realtime destination windows, silence and diagnostics. Rust initializes the loan and calls host stream, Mutex and atomic operations.

See [AUDIT-RESPONSE.md](AUDIT-RESPONSE.md) for earlier failure reproductions and regression checks.

## Reproduction limits

The original dependency copies came from integration d45a2a5d. Base files were compared with snapshot 007. Only selected definitions are joined. The portable build needs record arguments, nested values or floats beyond the integer-only import surface. The source audit checks the actual joins for duplicate and unresolved declarations, dynamic byte comparisons, i64 slices and large fixed locals. The Wasm linker reserves a 1 MiB stack. This check cannot bound all transitive stack use. The native host supplies storage and typed services. A portable build does not run the entire host stack.

## Paired baseline

In 11 paired runs of 100,000 `ply_stretch` calls, the Rust median was 52,708 ns. K including the ABI took 81,375 ns (1.54 times Rust). Every checksum matched. Maximum resident size was 1,949,696 bytes for the combined process. The samples are in `oracle/bench.txt`. The machine was shared, so small timing differences are inconclusive.
