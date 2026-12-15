# Media port study

## State, evidence and misses

The live capture ring and the JSON checkpoint ring have separate representations. A full ring advances the producer cursor and accumulates one pending loss range. The delivery sequence advances only when the consumer sees a gap or item. At 32 and 33 chunks the vectors distinguish a full ring from a loss. Seed 813 varies peak samples. The cases cover rewound clocks, the web duration boundary, a fragmented container, missing fields and malformed chunks. A serde struct may also arrive as a sequence. K accepts exactly five fields with the correct unsigned widths and distinguishes the largest valid sequence from a missing value. Merging changed checkpoint fields preserves unknown properties in compact sorted input.

K orders exclusive open, collision retry, write and removal, caps file size and computes the filename with SipHash-1-3. Host entropy comes from two words of RandomState. A fixed-key vector checks the hash layout against DefaultHasher. Actual random filenames cannot be compared byte for byte. The adapter handles PathBuf, time, entropy, the real filesystem, injected capture methods and typed Door errors. Private cases inject retry exhaustion, insufficient backing and a failed write. The first sweep accepted the start-only error branch on a stop operation. The expanded admission test now sends an AlreadyRecording failure to stop and requires the generic error. The timed K loop crosses the ABI three times per recording.

## Reproduction results

med_request retains the pending capture operation, publication state and error choice. med_file issues directory, open, write and remove requests. The host executes those calls and lends the resulting handles and paths. med_fields updates only last in an existing gap object. Absent fields and extra metadata survive the round trip. The checkpoint decoder accepts the struct and five-slot forms of a chunk.

Rust still implements generic serde for AudioCodec, PcmChunk, RecordingOutput. These public trait implementations can receive arbitrary downstream serializers and visitors. The affected source rows remain partial.

The native library verified with 729 Lean-approved sites and 269 residual checks. The 97 Rust-derived vectors and 14 private cases passed on native O3, ASan/UBSan, Pilot and Node wasm32. All 26 named faults failed their selected cases. A separate seed-1 kmutate sample refused all 24 faults on wasm32. That tool treats compilation failure as a refusal. The named gate requires a failing test for every mutation. The supplemental equivalences, where present, refer to larger exploratory sweeps.

Seed 16742451095059 generated 1,000,000 reducer comparisons and 1,000,000 wire probes. Of the latter, 994,940 were invalid and K rejected each without publishing output. The remaining probes were valid JSON. The same loop exercises checkpoint, pcm. The seed, per-entry counts, commands and source hashes are in evidence.json. The corpus mixes nested values, Unicode and escape characters with control bytes, malformed UTF-8, truncation, unknown operations and policy boundaries. This samples the input space. It cannot establish equivalence for every possible serialized value.

The original and adapter runs matched 8 package tests by name. Bypassing K made the unmodified tests fail. With the adapter linked the registry passed 41 and ignored 23. The driver runs against the pinned Rust checkout, preserving the test source bytes.

## Dependencies and friction

Base snapshot 006 supplies text, radix, JSON pull and iterative skip operations. The schema wire helpers, Door and Doubles files come unchanged from the integration branch. The package order file lists the units actually linked. Rust supplies the original ModuleDoor and reducer interfaces. The local wire reader specializes compact serde_json::Value checkpoints and encodes effect and reply fields. It does not serve as an arbitrary text-to-JSON API. The ordinary pull stack falls back to an input-sized K arena for deep opaque values. The Rust projection accepts deeply nested K output.

The typed host interface retains PathBuf, strings, errors or edge references where required by the Rust caller. K refers to those values through slots, loans and completion tags. Device and Media use flat stream storage shared by both targets. Replaying a single source join avoids differences between native and wasm module imports. The test harness preserves separate copies of affected call paths to prevent a fault in one guard from changing another test.

## Baseline

The workload is 500,000 recording starts and stops including materializing the output. Each arm ran once to warm up and seven times in alternating pairs. Median elapsed time was 12,508,510 ns in optimized Rust and 15,237,664 ns in optimized K (1.22× Rust). Median process peak RSS was 2,388 and 2,380 KiB respectively. All checksums agreed. Raw pairs are in oracle/baseline.json. Shared-host load and ABI costs affect timings. RSS includes the entire process.
