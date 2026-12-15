# Device port study

## State, evidence and misses

The monitor distinguishes an armed deadline of u64::MAX from a disarmed clock. The two streams have separate windows. A later push replaces the snapshot without moving the current deadline. Destroy disarms both windows and retains the last settled network. The replay covers early, boundary and late reads, both clock modes, all five connection kinds and three reachability states. Seed 71 varies the battery level.

The typed host supplies CPU count, architecture and OS. K normalizes the count, formats the projection, stores both clocks and owns queued and awaiting IDs, FIFO grant order and reply-slot reuse. The adapter still runs the Door callback loop and stores the borrowed event list and Json or DoorError replies. A full reply table must refuse insertion before moving any row. Queue corruption and duplicate gets are checked separately. The first mutation sweep missed a disabled event counter. The new events case checks the change and its subsequent read.

## Reproduction results

The library verified with 378 Lean-approved sites and 193 residual checks. Each of 44 Rust-derived cases and 8 private checks passed in native O3, native ASan/UBSan, Pilot and a Node wasm32 instance. The checked-in targeted mutations caused 15 failed test runs as expected. The supplemental kmutate sweep sampled four faults per local implementation file with seed 1. It refused 23 of 24 on the wasm32 replay. The only equivalent fault toggles upper-case digits while formatting base ten. See `mutation-survivors.tsv`. That sweep counts a build failure as refusal. The named mutation gate requires a test failure.

The package passed 11 cases with matching names on the original and adapter builds. The registry passed 41 and ignored 23 with this package substituted. This is one package per disposable workspace. Native callback traces are exercised by the real tests. The portable vectors cover deterministic operations. Coverage of real platform interactions is limited to those reached by the original tests. The samples do not exhaust the mutation space.

## Dependencies and friction

The build uses unchanged Base snapshot 004 text, radix and pull helpers and the shared Schema wire writer. Package `wire.lsrk` specializes compact JSON field traversal and reply emission for the typed boundary. The host converts the Rust public types and provides normalized JSON. K validates the documents and decides state and effects. Door and Doubles snapshots are vendored for the interface. The integration harness uses the real Rust Door and L1Reducer traits. The vendored Door stream owner takes Arena[DoorRow], whose exported ABI fails on wasm32. The local K stream specialization uses flat loans so both targets execute the same code. See `order` for exactly which files enter the binary. There is no build-time extraction of Rust declarations.

The compiler's native record import only supports plain fixed-width fields. It does not express a borrowed Rust object graph or an imported callback trait. A fixed source order avoids separate native and wasm implementations. Scratch files need C-safe names. A per-run wasm linker alias compensates for clang requesting a versioned linker name. Short outputs are unpublished scratch and the caller may grow the loan and retry. Native ownership remains partial. The adapters and harness are excluded from the ported line totals.

## Baseline

The workload is one million battery values with two changing flags. Each arm ran once to warm up and seven times in alternating pairs. Median elapsed time was 7,426,384 ns in optimized Rust and 9,282,203 ns in optimized K (1.25× Rust). Median process peak RSS was 2,292 and 2,276 KiB respectively. The checksums agreed. The raw pairs are in `oracle/baseline.json`. Shared-host load, startup, allocation and boundary costs limit comparisons. Peak RSS includes the entire process. These figures do not estimate independent kernel allocation or application throughput.
