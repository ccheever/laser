# Crypto study

The UUID slice passed 1 three-arm test, 1,000 seeded comparisons including refusal and retry, and rejected a variant mask of 64 instead of 128. The early build approved 9 of 15 sites. The cursor and nibble indices still needed runtime checks. K writes caller storage where Rust allocates a String.

The original offline workspace failed with `can't checkout from 'https://github.com/expo/ibex3': you are in the offline mode (--offline)`. The scratch workspace copies both crates and trims the original lock, checking all version and checksum pins. Both locked release suites passed. Initial tool errors were `ar: illegal option -- D`, `libm.tbd:4:20: error: unknown architecture` and `Unknown attribute kind (105)`. The harness uses installed llvm-ar, SDK 26 and Rust thin LTO respectively.

Baseline plan before measuring is seven alternating pairs of 4 KiB stream draws with identical checksums. Record elapsed time and peak RSS of each process, plus a repeated reference as a noise check. Medians describe this machine only.

## Completed crate

All four inline Rust tests passed in K on three arms and Wasm32. Two joined std tests passed on three arms too. Both release targets reported 341/384 sites approved and 43 residual. Differential coverage includes 1,280 draws (empty through 65,536), 128 clones, 3,456 digests, 1,000 UUIDs and short output retries. All eight source mutations failed their tests. K owns all algorithms. The host supplies fixed storage. K's explicit shifts needed typed left operands for expressions such as 64 minus a u32 shift. Standalone joining avoids an unsupported K std import. SHA-512 accepts a separate prefix for reuse by trust.

Each process ran 4,096 draws of 4,096 bytes from seed 1 and typescript, consuming one rotating byte per draw and black-boxing the whole buffer. Rust and K shared a release driver and preallocated buffers. Columns are Rust ns and RSS bytes, K ns and RSS bytes, repeated Rust ns and RSS bytes, checksum. Process RSS includes both implementations and cannot isolate stack sizes.

```
23719958 2080768 25476250 2080768 24842083 2080768 525226
27026500 2080768 23907708 2080768 24024500 2080768 525226
25637209 2080768 23680459 2080768 25028708 2080768 525226
24682542 2080768 23897625 2080768 26967958 2080768 525226
24476208 2080768 23919042 2080768 26695666 2080768 525226
25314959 2080768 24147166 2080768 24130375 2080768 525226
23091917 2080768 24441041 2080768 24472708 2080768 525226
```

Median times were 24.68 ms Rust and 23.92 ms K. Pair order changes and the control spread preclude a speed claim. This does not measure digest latency, allocator costs in calling code or integration with either executor. Keep shipping Rust.

## Revised gate

The earlier manual test translations were replaced with 108 operations captured by running the inline cases and extra deterministic probes. All 35 three-arm tests and 33 Wasm tests passed. Lean approved 529/564 sites on each target. The eight source mutations still failed. The K-backed adapter passed all four inline tests and 165 exact-js-ibex tests. The upstream pinned_sdk_matrix_on_ibex3 test was ignored because it requires external bundles. One Cargo fetch into the lane cache resolved the missing pinned git dependency for this run. The separate reference workspace still avoids that dependency for standalone checks.

The single check.sh bench smoke run printed 31524459 2064384 26919708 2064384 525226 (Rust ns and process RSS, K ns and process RSS, checksum). This supersedes the earlier timing plan. No performance conclusion follows.

The second compiler pin adds native shared flat record declarations. The stream snapshot, digest blocks and standard library functions use slices and fixed arrays, so there is no duplicated record declaration or record join to remove. The gate reads the current compiler pin on each stage.

## Post-audit and compiler 2f0700f0

After the two audit rounds and Update 3 (`2f0700f0`), the crate added parted SHA-256/SHA-384/SHA-512 (`crypto_sha256_part/last`, `crypto_sha512_part/last`), 1 GiB adapter chunking for `digest` and `AgentStream::fill`, UTF-8 char-boundary truncation for >= 4 GiB labels, and `AgentStream` `Debug` matching Rust's three named fields. All scripts were rewritten to portable POSIX `sh` with no hard-coded lane paths and verified unedited from a clean copy with only `$KPORT/env.sh`.

On compiler `2f0700f0` and Rust `1.100.1`: 111 replayed vector operations, 43/43 three-arm tests, 41 Wasm tests, LEAN 672/731 on both native64 and wasm32, 3,011,009 generated differential comparisons (1,006,351 digests covering lengths 0..=520, block boundaries, parted, and 1M generated; 1,000,562 stream comparisons covering 12B UTF-8 cuts, counters past 256/65,536/`u32::MAX`, and 1M generated; 1,004,096 UUID comparisons), 31/31 mutations refused in `oracle/mutate.sh` (a `kmutate` count given here before was not reproducible from the check; see the round-2 section), 4 inline tests + 165 `exact-js-ibex` tests (1 upstream ignore), and 130,118 public rows including `2^32+77` byte fills and digests. Seeding skip-K faults into `digest`, `AgentStream::fill`, and `format_uuid` in the adapter caused `oracle/integrate.sh` to fail on all three (R9).

The single `check.sh bench` smoke row on `2f0700f0` was `30896208 2113536 35244458 2113536 525226` (Rust 30.90 ms, K 35.24 ms, peak RSS 2,113,536 B each, checksum 525226).

## Round-2 audit fixes and compiler 335a4d45

The round-2 audit (`AUDIT.md`) found two gaps in this crate, and `AUDIT-RESPONSE.md` gives the change for each. The K replay did not test the high word of the SHA-384/512 bit length (F1). The integrate stage accepted an adapter that returned the Rust answer without calling K (F4). Hashing 512 MiB in each of three arms would be too slow for the replay. Instead, the harvester records Rust's hash state after a 2^29 byte prefix, and K finishes the digest from that state. The skip-K stage makes the check fail when K is skipped: it changes one K export at a time and relinks the adapter. All 8 exports the adapter calls are shown reached, and the audit's own seed (Rust's `format_uuid` body) fails the check.

`kmutate`, run once per K file with every fault (818), found what the 31 hand-written rows missed. Three gaps: the part functions did not test their 128-byte alignment checks with a misaligned `before` or `data` length, and nothing tested that `crypto_new` clears words 16 to 31 of a reused state. Seven survivors are the same program (see `mutation-survivors.tsv`). An earlier version of this file cited 150/150 `kmutate` refusals. That count did not come from a reproducible run and is withdrawn.

On compiler `335a4d45` (update 6), with Rust `1.100.1`: 117 vector operations, 50/50 three-arm tests, 48 Wasm tests, LEAN 689/751 on native64 and wasm32 (672/731 before; the new vectors add sites and updates 5 and 6 approve more loop bounds), 3,011,009 differential comparisons (unchanged), 36/36 mutations refused, 4 inline tests and 165 `exact-js-ibex` tests (1 upstream ignore), 130,118 public rows, and 8 of 8 exports shown reached by the skip-K stage. The update 6 shared records, function parameters and borrowed arenas do not change this crate. The stream state is already a K-owned 33-word buffer, and the adapter keeps only the Rust types of the public interface. No timing was rerun, so the earlier smoke rows remain the only measurements.
