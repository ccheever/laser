# Web picture results

The web and 2D snapshots are vendored. Their public K helpers do not expose the cross-crate Session and Renderer callbacks. Local wp_start and wp_next form the request protocol for their session and producer calls. The game supplies a callback and the web dependency owns refusal details, catalogue storage, the frame encoder and the byte vectors. The asset snapshot is vendored unchanged. The shell borrows the asset ID supplied by the binding. K owns all input transfers, ordering, short-circuit rules, development seeds, recorded frame choice and digest serialization. The adapter is a synchronous dispatcher. A short destination refuses before changing any byte. Valid catalogues fit a u32 buffer since each digest corresponds to a larger catalogue row.

Four real catalogues exercise zero, one, two and nine seeded records. Initially the harness expected a bad digest error for an empty catalogue. Rust returned 0 because no record was requested. The corrected assertion checks both the ignored case and errors for wanted rows. The same harness runs on the adapter, including input and output effects. Easel exercises successful delivery and upload. The macro itself binds Rust symbols and the standalone Wasm smoke test covers digest publication.

The paired baseline times 20,000 absent calls. Both sides allocate refusal messages in the same session dependency. The extra request crossings cost time. RSS is process-wide. The host and short run do not establish shipping parity.

## Recorded checks

The archive passed 26 three-arm tests both without Rust and after a fresh Rust harvest. All 20 targeted mutations failed replay. Lean approved 3 sites and left 3 residual. The original and adapted builds passed the same 71 tests. Bypassing a K call in a disposable overlay caused 1 test failures. The driver verifies test names and counts.

The second Wasm check builds the release Easel library twice and runs both in Node. It compares the asset ID, arrival flag and all four refusal codes and message bytes on a fresh session. Native integration covers successful transfers. No browser ran.

Across seven alternating release pairs on compiler 335a4d45 (update 6), Rust took a median 443,459 ns and K through the adapter took 583,250 ns. The per-pair K/Rust ratio ranged from 1.23 to 1.46, so K is slower here. Median peak RSS was 2,080,768 bytes for Rust and 2,129,920 bytes for K. Every paired digest matched. The host load average was about 34. The update 4 run gave 344,541 and 478,041 ns. See bench.json for the individual samples.

## Mutation audit and compiler update 4

The first automatic sweep missed a too-strict capacity check and an overly broad command range. The harvest now replays every catalogue at exact capacity as well as with spare space, including zero entries. Invalid operation IDs 6 and u32::MAX must stop immediately. The repeated sweep refused all 40 faults.

The adapter now asks K to check the output capacity before allocating. A synthetic count of 536,870,911 is admissible and 536,870,912 fails. The boundary test uses a count and avoids allocating a four GiB slice.

The auditor confirmed catalogue and session behavior, including the eight additional mutations. The Linux host lacked a linker and an offline Cargo dependency. The new driver searches the active Rust toolchain for wasm-ld when it is absent from PATH. On this host a fresh-cache run without the standalone linker passed. The archive also passed all Easel tests with the offline registry available.

The full run used rustc 1.100.1 (20ddd0171 2026-11-25) and compiler `9d7587d8ff26367b49c573e7b913cfbdd79e2d64` on macOS arm64. This revision has not been rerun on Linux. The standalone run omitted both Rust tree variables and the Rust revision. Its K and vector hashes in oracle/k-only.json match the full run in evidence.json.
