# Audit response for game/foresight

## Update 7 independent audit

The audit found no incorrect answers. The [full check](evidence.json) ran with Laser `3214567e` and rustc 1.100.1 (20ddd0171 2026-11-25). It passed 146 cases per execution path and rejected 64 fixed changes. The fixed mutation results include FD trap 2, budget equality case 144, worker stride case 145. Case numbers start at one.

### PNG truncation and dependent execution

The [Rust decoder](oracle/vectors.rs) supplies the full refusal result at lengths 18 through 21 and 43 through 46. At 19 and 44 only eleven bytes remain at the next chunk, and Rust returns TruncatedChunk. The fixed FD change reaches a checked underflow and is rejected by Wasm replay. FA, FB, FC and FE already failed replay. The million-input generator for each of five operations still runs.

The auditor could not build chronobounce without Metal. On this arm64 host xcrun found Metal and the unmodified dependent passed all seven tests. On macOS a failed Metal lookup now records the dependent as skipped with the failing probe status. The local overlay, consumer, entry trace and substitution controls still run. A build or test failure after a successful lookup fails the check.

### Remaining rollout boundary

K now applies the u32 branch budget to the original u64 candidate count before narrowing. The parallel iterator asks K for each next job, including the final stride beyond u32::MAX. Private cases cover the exact maximum, one past it, the u64 maximum, empty workers, stride equality and overflow. Three additional sampled edits passed the initial replay. The new test_fs_observation_completion checks counter reset, absent observations, exact last-step limits and the first excess page. All three edits now fail and are in the fixed list. The overlay reaches fs_next_job. Live Sim, Game, generic observations and threads are still host responsibilities. The schedule and observation lists still use u32 slice lengths, so lib.rs stays partial.

### F-2 · Shared provider drift

The [game manifest](oracle/game.json) covers every file in vendor/game, including the refreshed shader_fns.lsrk from game/math. The check compares the file inventory and SHA-256 values in detached copies, plus every provider byte in a full checkout. Substituting the old shader file on either side failed the check in separate negative controls. The base copies match snapshot 007. This crate does not join the shader module.

### Audit evidence and earlier F-D

The [sample manifest](oracle/sweeps.json) binds 80 new trials to the compiler pin, joined sources, imports, all vendor files, scripts, private tests, vectors and result ledgers. The fast and full commands operate in the mutated copy. Replay refused 80 trials. The [equivalence table](mutation-survivors.tsv) accounts for the other 0. No timeout counted. Earlier pins remain historical. The [source gate](oracle/adapter/witness.py) refused 51 omitted calls and the [substitution control](oracle/adapter/substitutions.py) refused 51 Rust-answer candidates before compilation. The positive native tests entered all 37 distinct targets. The separately compiled bypass failed 1 Rust tests.

## Prior rounds

## F-C. PNG block and envelope boundaries

Rust supplies the stored block lengths for filtered inputs of 65,534, 65,535 and 65,536 bytes and the audit images 16,385 × 1, 1 × 16,385 and 127 × 129. The fixed suite reduces the block cap to 65,534. Wasm also checks the first stored length and inflates and compares every scanline. FM1, FM4 and FM5 now face CRC-valid 33-, 34- and 35-byte envelopes, both inconsistent lengths and a content-only identity mismatch.

The [generator](oracle/generated.rs) compares complete PNG bytes for seven fixed and 500 seeded dimensions and checks reinjection and decoding. It compares one million inputs per public operation plus a million forced windowed decodes and a million forced windowed injections. Both decode paths accepted 251,216 and both injection paths accepted 531,249. Encoding accepted 999,999. Complete refusal payloads must match.

The host lends bounded windows and carries offsets in 64 bits. K plans sizes, scans chunks, decides replacement, computes CRC and Adler state and emits stored blocks. Direct tests exercise a 2³²-byte RGBA length, a pixel offset of 2³², a maximum-length chunk and a save above the cap. These are length and offset tests. No multi-GiB allocation was made. The supplemental Rust consumer compares the audit image sizes, empty-window queries and carry diagnostics. The latter two queries and the error renderer were absent from the original runtime trace. Chronobounce ran on this host.

K now indexes observations in original slot order within each entity key, consumes the last duplicate once and records unconsumed rows. Tests cover repeated and missing keys, maximum keys, empty or short loans, full tables, overflow refusal and first-tick retention. Host callbacks supply opaque equality and observations. The `moment.rs` omission test below deleted the entire installer section from the audit's Q1F reproduction.

## F-D. Proving adapter substitution

The [reviewed manifest](oracle/adapter/entries.json) binds the exact installed text and ordered call sites for each replacement file. The integration driver verifies this before building. In a separate scratch copy, restoring `moment.rs` to its original Rust implementation stopped the integration stage with `ValueError: src/moment.rs: expected K calls`. The ordinary check rejects original files and all 51 single-call omissions in memory.

The integration-only native object records each imported entry in an atomic flag. Only positive runs contribute. All 35 distinct targets were observed. The check fails if any flag is missing. The [evidence](evidence.json) lists these under `integration.bindings`. This is entry coverage across the suites and supplemental probes. It does not establish branch coverage or show which caller reached a shared target. The existing `fs_sample_frame` bypass still caused 1 Rust test failure.

## Reproduction and scope

The archived run used Laser `9d7587d8` and `rustc 1.100.1 (20ddd0171 2026-11-25)` on macOS arm64. All 115 differential vectors and 18 private cases passed on optimized native, sanitizer, Pilot and Wasm. The gate detected all 56 fixed changes. The K overlay passed 11 default local tests and 7 in `chronobounce`. The full [evidence](evidence.json) includes the commands, tool identities, counts and negative control.

Run `./check.sh` as described in the [README](README.md). Cargo supplies artifact paths through its JSON messages. K builds with `RUST_TREE` unset. This run did not exercise Linux x86-64. The [coverage table](coverage.csv) identifies remaining Rust work.

The [mutation sample](oracle/kmutate.tsv) covered all 6 implementation files. Of 240 seeded changes, the initial replay refused 225. Added tests cover 9 more and the other 6 have [equivalence arguments](mutation-survivors.tsv). The log keeps the original verdicts.

## Earlier audit

### F1. Negative-zero shake and M5

The first new Rust vector failed at replay index 1 before changing K. It captures the reported pose with all three translations equal to negative zero, two frames, negative-zero shake and gain 0.5. The reference gives positive-zero x and y on frame zero and negative-zero x and y on frame one. `fs_trigger` now writes shake only when strictly positive. The gain clamp still preserves negative zero. The loan test no longer asserts a wrong amplitude. `fs_zero_frame` compares both frames, including z and the bus gain, with Rust. Additional cases exercise both zero signs and NaNs. The fixed mutation list reintroduces the old comparison and must fail. The mutation search also exposed gaps in `test_fs_order_edges` and `test_fs_resume_edges`. They now check asymmetric loans, invalid cursors and slots, and successful input consumption.

### F6. Generated PNG and EX3M inputs

`oracle/generated.rs` feeds the public unmodified Rust functions and the generated native K bindings through the same result conversion as the adapter. It compares complete values or complete refusal variants and fields. Inputs include missing, repeated, reordered and truncated chunks, invalid CRCs, malformed lengths, magic and versions, mismatched identities, zero dimensions and payloads on both sides of the size cap. On the first mismatch it reports the seed, case and generator state and saves the input bytes. The generator ran inside `./check.sh`.

| Operation | Compared | Accepted | Refused |
|---|---:|---:|---:|
| decode | 1,000,000 | 251,216 | 748,784 |
| inject | 1,000,000 | 531,249 | 468,751 |
| encode | 1,000,000 | 999,999 | 1 |


### F5. Shared base

That round used base snapshot 006, including the decimal records used by the number module. The check verifies every byte against the latest snapshot in a checkout. Detached mutation copies check a committed hash manifest. The check prints the matching version and refuses drift.

### F7. Host counts and adapter bypass

`oracle/adapter/run.py` runs the original local suite and compares its measured pass and ignore counts with the K overlay. No host count is pinned. Bypassing `fs_sample_frame` caused 1 Rust test to fail. The control requires an actual test failure and restores the source before running the unchanged suites. Compile failures do not qualify.
