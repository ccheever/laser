# Media port study

## State, evidence and misses

The live capture ring and the JSON checkpoint ring have separate representations. A full ring advances the producer cursor and accumulates one pending loss range. The delivery sequence advances only when the consumer sees a gap or item. At 32 and 33 chunks the vectors distinguish a full ring from a loss. Seed 813 varies peak samples. The cases cover rewound clocks, the web duration boundary, a fragmented container, missing fields and malformed chunks. A serde struct may also arrive as a sequence. K accepts exactly five fields with the correct unsigned widths and distinguishes the largest valid sequence from a missing value. Merging changed checkpoint fields preserves unknown properties in compact sorted input.

K orders exclusive open, collision retry, write and removal, caps file size and computes the filename with SipHash-1-3. Host entropy comes from two words of RandomState. A fixed-key vector checks the hash layout against DefaultHasher. Actual random filenames cannot be compared byte for byte. The adapter handles PathBuf, time, entropy, the real filesystem, injected capture methods and typed Door errors. Private cases inject retry exhaustion, insufficient backing and a failed write. The first sweep accepted the start-only error branch on a stop operation. The expanded admission test now sends an AlreadyRecording failure to stop and requires the generic error. The timed K loop crosses the ABI three times per recording.

## Reproduction results

The library verified with 616 Lean-approved sites and 225 residual checks. Each of 97 Rust-derived cases and 7 private checks passed in native O3, native ASan/UBSan, Pilot and a Node wasm32 instance. The checked-in targeted mutations caused 20 failed test runs as expected. The supplemental kmutate sweep sampled four faults per local implementation file with seed 1. It refused 24 of 24 on the wasm32 replay. That sweep counts a build failure as refusal. The named mutation gate requires a test failure.

The package passed 8 cases with matching names on the original and adapter builds. The registry passed 41 and ignored 23 with this package substituted. This is one package per disposable workspace. Native callback traces are exercised by the real tests. The portable vectors cover deterministic operations. Coverage of real platform interactions is limited to those reached by the original tests. The samples do not exhaust the mutation space.

## Dependencies and friction

The build uses unchanged Base snapshot 004 text, radix and pull helpers and the shared Schema wire writer. Package `wire.lsrk` specializes compact JSON field traversal and reply emission for the typed boundary. The host converts the Rust public types and provides normalized JSON. K validates the documents and decides state and effects. Door and Doubles snapshots are vendored for the interface. The integration harness uses the real Rust Door and L1Reducer traits. The vendored Door stream owner takes Arena[DoorRow], whose exported ABI fails on wasm32. The local K stream specialization uses flat loans so both targets execute the same code. See `order` for exactly which files enter the binary. There is no build-time extraction of Rust declarations.

The compiler's native record import only supports plain fixed-width fields. It does not express a borrowed Rust object graph or an imported callback trait. A fixed source order avoids separate native and wasm implementations. Scratch files need C-safe names. A per-run wasm linker alias compensates for clang requesting a versioned linker name. Short outputs are unpublished scratch and the caller may grow the loan and retry. Native ownership remains partial. The adapters and harness are excluded from the ported line totals.

## Baseline

The workload is 500,000 recording starts and stops including materializing the output. Each arm ran once to warm up and seven times in alternating pairs. Median elapsed time was 6,302,933 ns in optimized Rust and 25,271,896 ns in optimized K (4.01× Rust). Median process peak RSS was 2,332 and 2,332 KiB respectively. The checksums agreed. The raw pairs are in `oracle/baseline.json`. Shared-host load, startup, allocation and boundary costs limit comparisons. Peak RSS includes the entire process. These figures do not estimate independent kernel allocation or application throughput.
