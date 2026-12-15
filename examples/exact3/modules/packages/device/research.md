# Device port study

## State, evidence and misses

The monitor distinguishes an armed deadline of u64::MAX from a disarmed clock. The two streams have separate windows. A later push replaces the snapshot without moving the current deadline. Destroy disarms both windows and retains the last settled network. The replay covers early, boundary and late reads, both clock modes, all five connection kinds and three reachability states. Seed 71 varies the battery level.

The typed host supplies CPU count, architecture and OS. K normalizes the count, formats the projection, stores both clocks and owns queued and awaiting IDs, FIFO grant order and reply-slot reuse. The adapter still runs the Door callback loop and stores the borrowed event list and Json or DoorError replies. A full reply table must refuse insertion before moving any row. Queue corruption and duplicate gets are checked separately. The first mutation sweep missed a disabled event counter. The new events case checks the change and its subsequent read.

## Reproduction results

The dev_request frame keeps the action and request id while the edge or Door runs. dev_batch copies a complete pending batch before clearing it. A short loan leaves the live batch intact. A request woken during delivery goes into the next batch. K quotes raw OS and architecture strings with base_quote. The normalized battery level is compared by class for NaN and by bits otherwise, including signed zero and subnormal inputs.

Rust still implements generic serde for ConnectionKind, NetworkSnapshot, BatterySnapshot, StaticDeviceInfo. These public trait implementations can receive arbitrary downstream serializers and visitors. The affected source rows remain partial.

The native library verified with 760 Lean-approved sites and 478 residual checks. The 51 Rust-derived vectors and 15 private cases passed on native O3, ASan/UBSan, Pilot and Node wasm32. All 25 named faults failed their selected cases. A separate seed-1 kmutate sample refused all 24 faults on wasm32. That tool treats compilation failure as a refusal. The named gate requires a failing test for every mutation. The supplemental equivalences, where present, refer to larger exploratory sweeps.

Seed 16742451095059 generated 1,000,000 reducer comparisons and 1,000,000 wire probes. Of the latter, 994,940 were invalid and K rejected each without publishing output. The remaining probes were valid JSON. The same loop exercises battery, device_info_json. The seed, per-entry counts, commands and source hashes are in evidence.json. The corpus mixes nested values, Unicode and escape characters with control bytes, malformed UTF-8, truncation, unknown operations and policy boundaries. This samples the input space. It cannot establish equivalence for every possible serialized value.

The original and adapter runs matched 11 package tests by name. Bypassing K made the unmodified tests fail. With the adapter linked the registry passed 41 and ignored 23. The driver runs against the pinned Rust checkout, preserving the test source bytes.

## Dependencies and friction

Base snapshot 006 supplies text, radix, JSON pull and iterative skip operations. The schema wire helpers, Door and Doubles files come unchanged from the integration branch. The package order file lists the units actually linked. Rust supplies the original ModuleDoor and reducer interfaces. The local wire reader specializes compact serde_json::Value checkpoints and encodes effect and reply fields. It does not serve as an arbitrary text-to-JSON API. The ordinary pull stack falls back to an input-sized K arena for deep opaque values. The Rust projection accepts deeply nested K output.

The typed host interface retains PathBuf, strings, errors or edge references where required by the Rust caller. K refers to those values through slots, loans and completion tags. Device and Media use flat stream storage shared by both targets. Replaying a single source join avoids differences between native and wasm module imports. The test harness preserves separate copies of affected call paths to prevent a fault in one guard from changing another test.

## Baseline

The workload is one million battery values with two changing flags. Each arm ran once to warm up and seven times in alternating pairs. Median elapsed time was 4,770,524 ns in optimized Rust and 5,937,028 ns in optimized K (1.24× Rust). Median process peak RSS was 2,308 and 2,300 KiB respectively. All checksums agreed. Raw pairs are in oracle/baseline.json. Shared-host load and ABI costs affect timings. RSS includes the entire process.
