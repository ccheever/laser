## Hitstop

K owns the captured ten pose words, countdown, amplitude and gain. It derives shake polarity from the elapsed frame count. A zero trigger leaves the old tracker untouched. No heap is used. The 27 vectors include the five-frame Drift test with its final live frame and seeded live positions, gain clipping and negative amplitudes. The vectors do not exercise simulation advancement or a real fork. The installed 26.5 SDK works with the pinned linker.

## PNG

The K encoder streams filter bytes into stored blocks, avoiding the separate raw and zlib arrays. It computes the capacity in u64 and admits a borrowed u32-sized destination. The adapter allocates the Rust output requested by K. Decoding validates the first moment, while injection checks the entire stream. The original inline tests still use their own CRC helper to manufacture damaged inputs. No Rust codec body is used in the adapter. The first Adler mutation escaped a dynamic eq_at comparison. The retained mutation fails after switching to checking every byte. See the lane BLOCKERS.md. The 11 crate and 7 Chronobounce tests pass with hitstop and PNG replaced. This is file-level integration only.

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
Insertion and matching are quadratic in dense cases, a regression against
BTreeMap. The first offset implementation used stable insertion sort. The adapter retains
checkpoint leases and opaque values, invokes PartialEq, Sim and job methods
and allocates vectors. The Data derive, encode/decode, generic input, world,
fork and worker interfaces are unavailable in the vendored modules.
No local substitute for simulation is used. Window metadata is duplicated
alongside the checkpoint handles. K's raw byte operations replace Rust's
chunk assembly, endian read/write, CRC, Adler and stored-deflate helpers.

The provider refresh replaces the initial offset insertion sort with
base snapshot 006 base_sort32. It sorts the indices with original-position
tie breaking. The entity/tick result table still uses insertion.


## Input order and corruption

Cairn's press_at helper and the original stable sort and due condition supply
four tied and unsorted schedules. Recomputed CRCs isolate invalid magic,
version and payload length. All previous damaged inputs remain in the suite.

## Final integration

K owns the carry request and completion transitions. It selects checkpoint slots by tick, and the host retains the leases. Both branch loops pass a ten-word state to fs_resume. K requests an input, step or sample, processes success or refusal and stops on the corresponding budget boundary. The host drives actual game forks, threads, closures and generic comparisons. K orders worker results. fs_decode now requests capacity and copies the validated save into the caller's buffer. Private tests exercise refusal, missing samples and carry transitions. The 11 original local and seven Chronobounce tests passed.

The checks scan joined declarations and calls, literal byte comparisons, integer slices and fixed local arrays. Floating-point arithmetic was reviewed separately. Both K targets also built with the Rust source path absent. The shared input is provider revision 3b5476346. The module list names the exact files used. Snapshot 006 and the provider files are copied unchanged where used. There is no local game engine substitute.

## Compiler and mutation audit

K writes the four carry errors including unpadded hexadecimal schema tags, full-width decimal ticks and host-supplied nested error details. Nine new Rust cases check tag mismatch, decode failure and missing checkpoints. The host owns the generic Data codecs and Sim handles. Wasm checks both sides of the 4 MiB limit with independently checksummed chunks, then inflates a multi-row image spanning a stored DEFLATE block boundary and compares every pixel. The original dynamic eq_at repro passes at this pin. Explicit byte comparisons remain in the replay.

## Independent audit response

The archived run used Laser `9d7587d8` and `rustc 1.100.1 (20ddd0171 2026-11-25)` on macOS arm64. All 103 differential vectors and 11 private cases passed on optimized native, sanitizer, Pilot and Wasm. The gate detected all 35 fixed changes. The K overlay passed 11 default local tests and 7 in `chronobounce`. The full [evidence](evidence.json) includes the commands, tool identities, counts and negative control.

The [finding-by-finding response](AUDIT-RESPONSE.md) describes the regressions and fixes. The fresh [mutation sample](oracle/kmutate.tsv) included 160 faults across 4 implementation files. Replay caught 151 immediately. Tests cover 4 more and 5 are equivalent. The ordinary gate runs the separate fixed list.

## Final measurements

Lean approved 482 of 805 sites per target under entry assumptions. The other 323 sites retain runtime checks.

For hitstop_10000, 11 paired release samples had matching checksums. Rust took a median 441,500 ns and K including the ABI took 310,375 ns. Joint peak RSS was 2,129,920 bytes. These samples cannot isolate per-language memory or predict frame times. See [raw samples](oracle/bench.txt).
