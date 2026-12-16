# Device port study

## State, evidence and misses

The monitor distinguishes an armed deadline of u64::MAX from a disarmed clock. The two streams have separate windows. A later push replaces the snapshot without moving the current deadline. Destroy disarms both windows and retains the last settled network. The replay covers early, boundary and late reads, both clock modes, all five connection kinds and three reachability states. Seed 71 varies the battery level.

The typed host supplies CPU count, architecture and OS. K normalizes the count, formats the projection, stores both clocks and owns queued and awaiting IDs, FIFO grant order and reply-slot reuse. The adapter still runs the Door callback loop and stores the borrowed event list and Json or DoorError replies. A full reply table must refuse insertion before moving any row. Queue corruption and duplicate gets are checked separately. The first mutation sweep missed a disabled event counter. The new events case checks the change and its subsequent read.

## Reproduction results

The dev_request frame keeps the action and request id while the edge or Door runs. dev_batch copies a complete pending batch before clearing it. A short loan leaves the live batch intact. A request woken during delivery goes into the next batch. K quotes raw OS and architecture strings with base_quote. The normalized battery level is compared by class for NaN and by bits otherwise, including signed zero and subnormal inputs.

Rust still implements generic serde for ConnectionKind, NetworkSnapshot, BatterySnapshot, StaticDeviceInfo. These public trait implementations can receive arbitrary downstream serializers and visitors. The affected source rows remain partial.

D1 and D2 are refused by the existing replay. For D3, one_spare checks the short queue with one free word and the complete two-word insertion. The generated map comparison also exercises reuse after removal. OS and architecture are quoted by K across UTF-8 chunks, with quote boundaries removed by the host. The external test checks both returned values, including an emoji split by the nominal chunk size, controls, quotes, backslashes and literal marker bytes.

The native library verified with 762 Lean-approved sites and 487 residual checks. The 52 Rust-derived vectors and 21 private cases passed on native O3, ASan/UBSan, Pilot and Node wasm32. All 43 named faults failed their selected cases. The seed-1 kmutate discovery run tried 207 faults. It reported 205 refusals. Of 2 survivors, 2 have equivalent results and 0 prompted regression tests. The oracle/mutation-pins.tsv manifest binds this run to compiler 3214567e49a7 and to the discovery inputs. The tool counts compilation and execution failures as refusals. Removing the successful JSON decoder exit can leave a test looping. A 60-second V8 deadline now bounds that case. The separate named gate requires an actual failed test for each edit.

Seed 16742451095059 generated 1,000,000 typed reducer comparisons and 1,000,000 wire probes. K refused all 994,940 invalid probes without publishing output. The other probes were valid JSON. The same loop exercises battery, device_info_json. The corpus includes Unicode, escape characters, controls, malformed UTF-8, truncation, nested values, unknown operations and policy boundaries.

The original and adapter runs matched 11 package tests by name. The native-only and all-K controls each failed the unmodified tests. All 15 individual wrong answers failed an original test after a successful K return. The original crate and adapter also agreed on the 131,080-byte text probe. All 9 required native entries ran in the passing package suite. With K enabled the registry passed 41 and ignored 23. The successful package and registry runs called 15 distinct K entries directly. See evidence.json for per-run counts. Functions outside the static graph from those entries have rung 2 evidence (dev_copy dev_end dev_field dev_publish). A static path to a function does not prove that every branch ran.

## Dependencies and friction

Base snapshot 007 supplies text, radix, JSON pull and iterative skip operations. The schema wire helpers, Door and Doubles files come unchanged from the integration branch. The package order file lists the units actually linked. Rust supplies the original ModuleDoor and reducer interfaces. The local wire reader specializes compact serde_json::Value checkpoints and encodes effect and reply fields. It does not serve as an arbitrary text-to-JSON API. The ordinary pull stack falls back to an input-sized K arena for deep opaque values. The Rust projection accepts deeply nested K output.

The typed host interface retains PathBuf, strings, errors or edge references where required by the Rust caller. K refers to those values through slots, loans and completion tags. Device and Media use flat stream storage shared by both targets. Replaying a single source join avoids differences between native and wasm module imports. The test harness preserves separate copies of affected call paths to prevent a fault in one guard from changing another test.

## Baseline

The workload is one million battery values with two changing flags. Each arm ran once to warm up and seven times in alternating pairs. Median elapsed time was 8,775,538 ns in optimized Rust and 13,138,004 ns in optimized K (1.50× Rust). Median process peak RSS was 2,360 and 2,356 KiB respectively. All checksums agreed. Raw pairs are in oracle/baseline.json. Shared-host load and ABI costs affect timings. RSS includes the entire process.
