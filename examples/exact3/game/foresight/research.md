## Update 7

K checks the dense indices of FsBranch rows, orders the worker returns and computes sample totals, saturating page counts and truncation in one pass. The K ring replaces two shifting histories with one tick array, a head and a count. Overwriting the oldest handle is constant time. Reverse lookup respects duplicate and backward ticks.

Rust retains generic Data codecs, checkpoint leases and live Sim, Game and observation handles. Both affected files remain partial. Negative Wasm calls exercise zero capacity, invalid heads and excessive counts and check that both the loan and the output stay unchanged.

## Hitstop

K owns the captured ten pose words, countdown, amplitude and gain. It derives shake polarity from the elapsed frame count. A zero trigger leaves the old tracker untouched. No heap is used. The 27 vectors include the five-frame Drift test with its final live frame and seeded live positions, gain clipping and negative amplitudes. The vectors do not exercise simulation advancement or a real fork. The installed 26.5 SDK works with the pinned linker.

## PNG

The K encoder streams filter bytes into stored blocks, avoiding the separate raw and zlib arrays. It computes lengths in u64 and borrows bounded destinations. For large images K accepts one stored block at a time and carries CRC and Adler state forward. The adapter allocates the Rust output requested by K. Decoding validates the first moment, while injection checks the entire stream. The original inline tests still use their own CRC helper to manufacture damaged inputs. No Rust codec body is used in the adapter. The first Adler mutation escaped a dynamic eq_at comparison. The retained mutation fails after switching to checking every byte. See the lane BLOCKERS.md. The 11 crate and 7 Chronobounce tests pass with hitstop and PNG replaced. This is file-level integration only.

## Rollouts and rewind

The original LineGame supplies the release oracle. The first rollout suite of 77 vectors included
aggregate versus split budgets, zero branches of work, page saturation,
first differences, tag refusal and eviction with capacities 0, 1, 2 and 8.
A full-length invalid PNG signature initially passed the K parser when
eq_at received a named slice constant. The eight-byte literal and a retained
bad-signature case repaired it. All 16 replacements in that suite were detected.
The real Cairn demo and parallel trials run through the adapter. They are
integration evidence, not standalone three-build simulations.

K owns a sorted entity/tick index and consumes the last observation per key.
A stable permutation and binary search now match B observations. Repeated membership checks and insertion in the first-difference table can still be quadratic, a regression against BTreeMap. The first offset implementation used stable insertion sort. The adapter retains
checkpoint leases and opaque values, invokes PartialEq, Sim and job methods
and allocates vectors. The Data derive, encode/decode, generic input, world,
fork and worker interfaces are unavailable in the vendored modules.
No local substitute for simulation is used. K stores tick metadata once and indexes the checkpoint handles. K's raw byte operations replace Rust's
chunk assembly, endian read/write, CRC, Adler and stored-deflate helpers.

The provider refresh replaces the initial offset insertion sort with
base snapshot 007 base_sort32. It sorts the indices with original-position
tie breaking. The entity/tick result table still uses insertion.


## Input order and corruption

Cairn's press_at helper and the original stable sort and due condition supply
four tied and unsorted schedules. Recomputed CRCs isolate invalid magic,
version and payload length. All previous damaged inputs remain in the suite.

## Earlier integration

K owns the carry request and completion transitions. It selects checkpoint slots by tick, and the host retains the leases. Both branch loops pass a ten-word state to fs_resume. K requests an input, step or sample, processes success or refusal and stops on the corresponding budget boundary. The host drives actual game forks, threads, closures and generic comparisons. K orders worker results. fs_decode now requests capacity and copies the validated save into the caller's buffer. Private tests exercise refusal, missing samples and carry transitions. The 11 original local and seven Chronobounce tests passed.

The checks scan joined declarations and calls, literal byte comparisons, integer slices and fixed local arrays. Floating-point arithmetic was reviewed separately. Both K targets also built with the Rust source path absent. The shared input is provider revision 03cc742837. The module list names the exact files used. Snapshot 007 and the provider files are copied unchanged where used. There is no local game engine substitute.

## Compiler and mutation audit

K writes the four carry errors including unpadded hexadecimal schema tags, full-width decimal ticks and host-supplied nested error details. Nine new Rust cases check tag mismatch, decode failure and missing checkpoints. The host owns the generic Data codecs and Sim handles. Wasm checks both sides of the 4 MiB limit with independently checksummed chunks, then inflates a multi-row image spanning a stored DEFLATE block boundary and compares every pixel. The original dynamic eq_at repro passes at this pin. Explicit byte comparisons remain in the replay.

## Independent audit response

## F-C. PNG block and envelope boundaries

Rust supplies the stored block lengths for filtered inputs of 65,534, 65,535 and 65,536 bytes and the audit images 16,385 × 1, 1 × 16,385 and 127 × 129. The fixed suite reduces the block cap to 65,534. Wasm also checks the first stored length and inflates and compares every scanline. FM1, FM4 and FM5 now face CRC-valid 33-, 34- and 35-byte envelopes, both inconsistent lengths and a content-only identity mismatch.

The [generator](oracle/generated.rs) compares complete PNG bytes for seven fixed and 500 seeded dimensions and checks reinjection and decoding. It compares one million inputs per public operation plus a million forced windowed decodes and a million forced windowed injections. Both decode paths accepted 251,216 and both injection paths accepted 531,249. Encoding accepted 999,999. Complete refusal payloads must match.

The host lends bounded windows and carries offsets in 64 bits. K plans sizes, scans chunks, decides replacement, computes CRC and Adler state and emits stored blocks. Direct tests exercise a 2³²-byte RGBA length, a pixel offset of 2³², a maximum-length chunk and a save above the cap. These are length and offset tests. No multi-GiB allocation was made. The supplemental Rust consumer compares the audit image sizes, empty-window queries and carry diagnostics. The latter two queries and the error renderer were absent from the original runtime trace. Chronobounce ran on this host.

K now indexes observations in original slot order within each entity key, consumes the last duplicate once and records unconsumed rows. Tests cover repeated and missing keys, maximum keys, empty or short loans, full tables, overflow refusal and first-tick retention. Host callbacks supply opaque equality and observations. The `moment.rs` omission test below deleted the entire installer section from the audit's Q1F reproduction.

The archived run used Laser `9d7587d8` and `rustc 1.100.1 (20ddd0171 2026-11-25)` on macOS arm64. All 115 differential vectors and 18 private cases passed on optimized native, sanitizer, Pilot and Wasm. The gate detected all 56 fixed changes. The K overlay passed 11 default local tests and 7 in `chronobounce`. The full [evidence](evidence.json) includes the commands, tool identities, counts and negative control.

The positive integration trace reached all 35 direct targets. The [finding-by-finding response](AUDIT-RESPONSE.md) describes the regressions and fixes. The fresh [mutation sample](oracle/kmutate.tsv) included 240 faults across 6 implementation files. Replay caught 225 immediately. Tests cover 9 more and 6 are equivalent. The ordinary gate runs the separate fixed list.

## Earlier measurements

Lean approved 560 of 912 sites per target under entry assumptions. The other 352 sites retain runtime checks.

For hitstop_10000, 11 paired release samples had matching checksums. Rust took a median 320,625 ns and K including the ABI took 300,209 ns. Joint peak RSS was 2,129,920 bytes. These samples cannot isolate per-language memory or predict frame times. See [raw samples](oracle/bench.txt).

## Update 7 measurements

See the [audit response](AUDIT-RESPONSE.md) for the new boundary cases, the observed mutation failures and the host limitations. The fixed-mutation runner checks a clean Wasm build first, then stops on the first failing case or K trap. The full positive suite still exercises every arm.

On Laser 3214567e, 123 Rust vectors and 23 private cases passed on each of native, sanitizer, Pilot and Wasm. All 64 fixed mutations were detected. The audit sample rejected 80 of 80 changes. No sample survived. The [evidence](evidence.json) records 11 default tests in both the reference and the overlay, plus 7 passing tests in chronobounce. Native integration reached 37 distinct binding targets. The source checks separately rejected 51 missing calls and 51 Rust-answer substitutions.

Lean approved 569 of 924 sites per target under entry assumptions. The other 355 sites retain runtime checks. The [paired release samples](oracle/bench.txt) for hitstop_10000 gave medians of 298,791 ns for Rust and 298,333 ns for K including the ABI. Peak RSS was 2,113,536 bytes for the shared process. The machine was busy and these samples do not predict whole-game performance.
