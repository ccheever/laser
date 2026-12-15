# Playback and realtime handoff

## Results

All 166 differential vectors and 17 private checks passed on optimized native, combined ASan/UBSan, Pilot and Node Wasm. The harness rejected 30 manually seeded mutations. A separate kmutate run rejected 147 of 151 changes, sampling up to 40 per implementation file. Build failures count as rejections. The 4 equivalent changes are explained in `mutation-survivors.tsv`. See `oracle/kmutate.tsv` for every sampled change.

Lean verification passed with 239/363 approved and 124 residual sites on native64 and 239/363 approved and 124 residual sites on wasm32 for the production unit in `modules`. The standalone build passed with RUST_TREE unset.

The reference and integrated audio-player suites each passed 32 tests. The integrated suite recorded 32 named test threads and 94 distinct observed K functions. The web-sounding suite passed 17 tests with 5 named K callers. The per-test contract requires 1,473 distinct test and entry pairs. The deliberate return-value corruptions are recorded separately. Neither tracing nor seeded mutations establish exhaustive branch coverage.

## State and execution

The check requires a freestanding Audio and Player Wasm module. It records the sorted player exports instead of a linker-dependent byte count. K constructs Player messages using the decimal writer from base 006. The Audio dependency supplies the nested reason. Of 64 local exports, 51 were observed directly in the original crate tests. Supplemental cases and examples exercise all remaining exports. The traces are recorded separately.

K owns clock, reserve decisions, ledgers and receipt requests, skip credit, tick advancement, fades, gain and PCM output. The integrated build joins the vendored Audio bank, wire decoder, scheduler inputs, mixer and ledger with the player. The same combined unit builds for Wasm. Its native Rust binding uses Audio’s const_eval_select bridge for two const functions, with RUSTC_BOOTSTRAP scoped to laser_k. The caller supplies typed buffers and dispatches requests. Music supplies tick sizing and mixing in K. The MusicScheduler object, factory, sound events, bank handles, device callback, mutexes, Arc and atomics are Rust services.

BatchQueue uses dense byte ranges. Realtime slots start with 4,096 bytes each and can grow on the submitting thread. K enforces the queue and command budgets and decides publication, drops, generation changes, pause behavior, lock contention handling and callback steps. The host performs copies and synchronization. The first Audio join allocated scratch per decode. Two unmodified tests each reported 12 callback allocations. The player now reserves and lends command rows to the same wire traversal. Both tests and the dependent warmed allocation checks pass.

The digest join previously omitted gd_utf8, making public string helpers unsafe to use with the old compiler. The build selects the unchanged helpers from Data and base snapshot 006. Five Rust comparisons cover the two inputs to gd_variant_fingerprint, including walk::fast and malformed UTF-8 in either position. Additional cases cover command counts through the 1,024-command boundary, inconsistent length claims, clock values above 2^53, shrink refusal, gain, generation and channel layout. The standalone player vectors use explicit mixer completions. The actual Audio mixer, Music and scripted stream run in native integration. The joined Wasm build was compiled, while the Wasm vector run exercises the player unit. The fast clock negative control is outside the default feature run.

The handoff rejects an empty or oversized packet before a full queue. Tests include a saturated drop counter and a zero-credit skip. Stereo counts, reservations and decoder row counts have boundary cases that require no large allocation. K returns a refusal before an oversized reservation reaches the host.

## Audit boundaries

K controls the packet queue, admission, drain order and music requests. Rust owns Arc/Mutex, payload storage, scheduler and stream factory calls, and u32 music buffer conversions. K controls playback, mixer, batch and bank decoding, ledger requests, reservations and volume refusal text. Rust retains typed storage, debug seed selection, receipt dispatch and u32 slice limits on reservations and output. K controls generation, ring admission and draining, pause, stereo order, silence, and bank, tick and sample-rate messages. Rust supplies locks, atomics, host copies, Audio error details and u32 slice conversions.

See [AUDIT-RESPONSE.md](AUDIT-RESPONSE.md) for failure reproductions and their regression checks.

## Reproduction limits

The original dependency copies came from integration d45a2a5d. Base files were compared with snapshot 006 at 49a000de2. Only selected definitions are joined. The portable build needs record arguments, nested values or floats beyond the integer-only import surface. The source audit checks the actual joins for duplicate and unresolved declarations, dynamic byte comparisons, i64 slices and large fixed locals. The Wasm linker reserves a 1 MiB stack. This check cannot bound all transitive stack use. The native host supplies storage and typed services. A portable build does not run the entire host stack.

## Paired baseline

In 11 paired runs of 100,000 stretch calls, Rust took a median 52,667 ns and K including the ABI took 81,292 ns (1.54 times Rust). Every checksum matched. Maximum resident size was 1,949,696 bytes for the shared process. This scalar measurement cannot isolate each arm’s memory cost or predict end-to-end throughput. See oracle/bench.txt for raw samples.
