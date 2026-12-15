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
base snapshot 002 base_sort32. It sorts the indices with original-position
tie breaking. The entity/tick result table still uses insertion.


## Input order and corruption

Cairn's press_at helper and the original stable sort and due condition supply
four tied and unsorted schedules. Recomputed CRCs isolate invalid magic,
version and payload length. All previous damaged inputs remain in the suite.

## Final measurements

The hitstop_10000 workload produced 11 paired samples with
matching checksums. Median elapsed nanoseconds were 291,500 for Rust
and 288,875 for K including the native boundary. Maximum resident
size was 2,129,920 bytes for the combined process. No per-language memory
or whole-game speed comparison follows. See [raw samples](oracle/bench.txt).

The final overlay used 84 Rust differential vectors, 84 three-arm tests,
84 Wasm replays and 19 detected K mutations. Lean approved
191 of 316 sites on each target, leaving 125 residual.
Approval is conditional on entry assumptions. The remaining sites retain
runtime checks. Only the vector subset runs on all builds. File-level
replay uses the native overlay and preserves the original Rust assertions.
The mixed package is not a standalone K implementation.

The shared refresh is from local merge d0361425. Provider sources live
under vendor/game. The fixed module list defines the actual build inputs.
Base files use snapshot 002. Native integer record imports cannot remove
the join on both targets. No other lane's source or compiler was patched.
