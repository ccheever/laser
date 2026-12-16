# Media port study

## State, evidence and misses

The live capture ring and the JSON checkpoint ring have separate representations. A full ring advances the producer cursor and accumulates one pending loss range. The delivery sequence advances only when the consumer sees a gap or item. At 32 and 33 chunks the vectors distinguish a full ring from a loss. Seed 813 varies peak samples. The cases cover rewound clocks, the web duration boundary, a fragmented container, missing fields and malformed chunks. A serde struct may also arrive as a sequence. K accepts exactly five fields with the correct unsigned widths and distinguishes the largest valid sequence from a missing value. Merging changed checkpoint fields preserves unknown properties in compact sorted input.

K orders exclusive open, collision retry, write and removal, caps file size and computes the filename with SipHash-1-3. Host entropy comes from two words of RandomState. A fixed-key vector checks the hash layout against DefaultHasher. Actual random filenames cannot be compared byte for byte. The adapter handles PathBuf, time, entropy, the real filesystem, injected capture methods and typed Door errors. Private cases inject retry exhaustion, insufficient backing and a failed write. The first sweep accepted the start-only error branch on a stop operation. The expanded admission test now sends an AlreadyRecording failure to stop and requires the generic error. The timed K loop crosses the ABI three times per recording.

## Reproduction results

med_request retains the pending capture operation, publication state and error choice. med_file issues directory, open, write and remove requests. The host executes those calls and lends the resulting handles and paths. med_fields updates only last in an existing gap object. Absent fields and extra metadata survive the round trip. The checkpoint decoder accepts the struct and five-slot forms of a chunk.

Rust still implements generic serde for AudioCodec, PcmChunk, RecordingOutput. These public trait implementations can receive arbitrary downstream serializers and visitors. The affected source rows remain partial.

X1 and X2 are covered by the existing replay. X3 changes a high timestamp shift. The nonce_high test uses fixed inputs on both sides of bit 31 and at bit 32, even though Rust supplies fresh entropy. The host lends short prefix and extension markers to med_filename and expands the returned bytes with the original UTF-8 pieces. The shared test compares a long filename failure. PCM drains use at most 4,096 output rows per loan. The test checks one gap and all 8,200 retained chunks.

The native library verified with 736 Lean-approved sites and 264 residual checks. The 100 Rust-derived vectors and 25 private cases passed on native O3, ASan/UBSan, Pilot and Node wasm32. All 54 named faults failed their selected cases. The seed-1 kmutate discovery run tried 207 faults. It reported 194 refusals. Of 13 survivors, 1 have equivalent results and 12 prompted regression tests. The original logs include misses before those tests were added. The tool counts compilation and execution failures as refusals. Removing the successful JSON decoder exit can leave a test looping. A 60-second V8 deadline now bounds that case. The separate named gate requires an actual failed test for each edit.

Seed 16742451095059 generated 1,000,000 typed reducer comparisons and 1,000,000 wire probes. K refused all 994,940 invalid probes without publishing output. The other probes were valid JSON. The same loop exercises checkpoint, pcm. The corpus includes Unicode, escape characters, controls, malformed UTF-8, truncation, nested values, unknown operations and policy boundaries.

The original and adapter runs matched 8 package tests by name. The native-only and all-K controls each failed the unmodified tests. All 9 required native entries ran in the passing package suite. With K enabled the registry passed 41 and ignored 23. The successful package and registry runs called 17 distinct K entries directly. See evidence.json for per-run counts. Functions outside the static graph from those entries have rung 2 evidence (med_step). A static path to a function does not prove that every branch ran.

The debug profile compared 54 checkpoint probes, including 26 panics. Both the panic text and the ordinary results had to match. The release generator checks wrapping at the counter limits. The adapter forwards the active profile to med_profile_step.

## Dependencies and friction

Base snapshot 007 supplies text, radix, JSON pull and iterative skip operations. The schema wire helpers, Door and Doubles files come unchanged from the integration branch. The package order file lists the units actually linked. Rust supplies the original ModuleDoor and reducer interfaces. The local wire reader specializes compact serde_json::Value checkpoints and encodes effect and reply fields. It does not serve as an arbitrary text-to-JSON API. The ordinary pull stack falls back to an input-sized K arena for deep opaque values. The Rust projection accepts deeply nested K output.

The typed host interface retains PathBuf, strings, errors or edge references where required by the Rust caller. K refers to those values through slots, loans and completion tags. Device and Media use flat stream storage shared by both targets. Replaying a single source join avoids differences between native and wasm module imports. The test harness preserves separate copies of affected call paths to prevent a fault in one guard from changing another test.

## Baseline

The workload is 500,000 recording starts and stops including materializing the output. Each arm ran once to warm up and seven times in alternating pairs. Median elapsed time was 9,456,298 ns in optimized Rust and 14,575,248 ns in optimized K (1.54× Rust). Median process peak RSS was 2,360 and 2,360 KiB respectively. All checksums agreed. Raw pairs are in oracle/baseline.json. Shared-host load and ABI costs affect timings. RSS includes the entire process.
