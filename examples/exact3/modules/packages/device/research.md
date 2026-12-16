# Device port study

## State, evidence and misses

The monitor distinguishes an armed deadline of u64::MAX from a disarmed clock. The two streams have separate windows. A later push replaces the snapshot without moving the current deadline. Destroy disarms both windows and retains the last settled network. The replay covers early, boundary and late reads, both clock modes, all five connection kinds and three reachability states. Seed 71 varies the battery level.

The typed host supplies CPU count, architecture and OS. K normalizes the count, formats the projection, stores both clocks and owns queued and awaiting IDs, FIFO grant order and reply-slot reuse. The adapter still runs the Door callback loop and stores the borrowed event list and Json or DoorError replies. A full reply table must refuse insertion before moving any row. Queue corruption and duplicate gets are checked separately. The first mutation sweep missed a disabled event counter. The new events case checks the change and its subsequent read.

## Reproduction results

The dev_request frame keeps the action and request id while the edge or Door runs. dev_batch copies a complete pending batch before clearing it. A short loan leaves the live batch intact. A request woken during delivery goes into the next batch. K quotes raw OS and architecture strings with base_quote. The normalized battery level is compared by bits, including signed zero, infinities, NaN payloads and subnormal inputs.

Rust still implements generic serde for ConnectionKind, NetworkSnapshot, BatterySnapshot, StaticDeviceInfo. These public trait implementations can receive arbitrary downstream serializers and visitors. The affected source rows remain partial.

D1 and D2 are refused by the existing replay. For D3, one_spare checks the short queue with one free word and the complete two-word insertion. The generated map comparison also exercises reuse after removal. OS and architecture are quoted by K across UTF-8 chunks, with quote boundaries removed by the host. The external test checks both returned values, including an emoji split by the nominal chunk size, controls, quotes, backslashes and literal marker bytes.

The native library verified with 818 Lean-approved sites and 510 residual checks. The 52 Rust-derived vectors and 28 private cases passed on native O3, ASan/UBSan, Pilot and Node wasm32. All 47 named faults failed their selected cases.

The retained seed-1 discovery runs for this package comprise 327 faults. The checks refused 311 edits. Of the 16 survivors, 7 are equivalent and 9 have regression cases. See oracle/mutation-pins.tsv and oracle/*/mutation-pins.tsv for the exact discovery inputs. The driver checks those digests before the Rust comparison. It reuses unchanged sweeps and includes the shared escape table sweep only in Media. Each additional file has a separate discovery corpus. Regression cases in K or in the comparison follow discovery. A build failure can refuse a discovery mutation. The separate named gate requires an actual failed test for each edit.

DevReading crosses the ABI without host packing. K publishes DevEvent rows in pages of 128, removes a detached ID in one call and formats HostReply pairs from both canonical projections. The host materializes the borrowed JSON event list and moves the opaque Door results. Additional comparison counts were events 1,000,000, pair 1,000,000, readings 1,000,000.

Seed 16742451095059 generated 1,000,000 typed reducer comparisons and 1,000,000 wire probes. K refused all 994,940 invalid probes without publishing output. The other probes were valid JSON. The same loop exercises battery, device_info_json. The corpus includes Unicode, escape characters, controls, malformed UTF-8, truncation, nested values, unknown operations and policy boundaries.

The original and adapter runs matched 11 package tests by name. The native-only and all-K controls each failed the unmodified tests. All 17 individual wrong answers failed an original test after a successful K return. The original crate and adapter also agreed on the 131,080-byte text probe. All 11 required native entries ran in the passing package suite. With K enabled the registry passed 41 and ignored 23. The successful package and registry runs called 17 distinct K entries directly. See evidence.json for per-run counts. Functions outside the static graph from those entries have rung 2 evidence (dev_copy dev_end dev_field dev_publish). A static path to a function does not prove that every branch ran.

## Dependencies and friction

Base snapshot 007 supplies text, radix, JSON pull and iterative skip operations. The schema wire helpers, Door and Doubles files come unchanged from the integration branch. The driver links the order file followed by units/*.lsrk and their shared imports. Rust supplies the original ModuleDoor and reducer interfaces. The local wire reader specializes compact serde_json::Value checkpoints and encodes effect and reply fields. It does not serve as an arbitrary text-to-JSON API. The ordinary pull stack falls back to an input-sized K arena for deep opaque values. The Rust projection accepts deeply nested K output.

The typed host interface retains PathBuf, strings, errors or edge references where required by the Rust caller. K refers to those values through slots, loans and completion tags. Device and Media share typed rows across targets. Replaying a single source join avoids differences between native and wasm module imports. The test harness preserves separate copies of affected call paths to prevent a fault in one guard from changing another test.

## Baseline

The workload is one million battery values with two changing flags. Each arm ran once to warm up and seven times in alternating pairs. Median elapsed time was 4,028,609 ns in optimized Rust and 5,464,128 ns in optimized K (1.36× Rust). Median process peak RSS was 2,396 and 2,304 KiB respectively. All checksums agreed. Raw pairs are in oracle/baseline.json. Shared-host load and ABI costs affect timings. RSS includes the entire process.
