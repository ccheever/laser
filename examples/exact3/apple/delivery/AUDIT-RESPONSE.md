# Apple delivery audit response

Run `./check.sh` with the pinned environment and Rust checkout. `./check.sh k` builds the committed K without that checkout.

## Round three

**Finding 1.** I first linked oracle/bounded.rs to the old adapter. A 4,294,967,297-byte bundle aborted inside the C entry at the ad_step unwrap with OverflowTrap. Stock returned false and the exact error `signed update metadata (4294967297 bytes) exceeds limit (67108864 bytes)`.

The adapter now asks ad_window for at most 65,536 bytes and passes ad_document the original size and cursor as u64. K checks host state and clock order, applies the vendored delivery limits and formats the oversized diagnostic. A valid request still lends the original bytes to the session. The same change covers stage_metadata.

The public fixture compares 72 results with Rust, including output clearing and diagnostic text. It covers the 256 KiB and 64 MiB limits and their neighbors, the window edge, 2^32 and its neighbors, failed hosts and zero clocks. The allocation is real and zero filled. The OS can supply its pages lazily. The bounded_abi stage repeats those calls with every generated slice conversion capped at 65,536 bytes. Both mixed omission checks and the direct stubs refuse skipping either new entry. The original host still owns signed decoding, storage and C allocations. The row remains partial.

**Finding 4.** The two Swift cases require macOS. The local stock and mixed runs each passed all five tests. The Linux audit observed the three portable cases. The check still records platform_cases separately.

**Finding 2.** The new sweeps on 3214567e cover `document.lsrk`, `file.lsrk`, `host.lsrk`. I kept the existing 3214567e samples for `publication.lsrk` after checking their original input hashes. The expanded manifest distinguishes the two groups. Across this crate 102 of 104 mutations failed the replay, with no timeouts. See mutation-survivors.tsv for equivalent changes.

Each check compares the compiler pin to K_PIN and verifies the digest of the compiler and replay inputs. These include all local and vendored K, tests, vectors, check.sh, check.py, sweep.py, wasm.js and the individual TSV. In scratch copies I changed the compiler and each input category independently. The evidence writer refused each change. All base files still match snapshot 007.

## Round two

**Finding 1, bypasses Q1X and Q1Y.** The ordinary open, open with prior and bootstrap now run in separate processes. The check links oracle/open.rs to the unmodified stock library and separately to the actual mixed adapter. That probe makes no direct K calls. For each route the mixed process must complete ad_open. This detects Q1Y. A second run substitutes a default result for that call and must change the public error bytes after removing the diagnostic markers. This detects Q1X even when the call still runs. The original null and empty input test must also fail with ad_open omitted.

The stock executable saves the exact lengths and bytes of its errors. The mixed executable compares each result in order for one million generated inputs per route and verifies end of file. See `open_comparisons`, the individual `integration_entries` and the commands in evidence.json. The malformed-input probe cannot create a store. The original tests exercise successful opens.

**Finding 3, platform coverage.** The two Swift cases remain macOS-only. Each target reports its own results under `platform_cases`. The round-two Linux audit observed all three portable cases.

## Round one

1. **Shared comparator risk.** The replay now checks lengths and compares each byte in `ad_same`. `test_ad_different_bytes` checks equal bytes, both ends of the buffer and unequal lengths. The production checks still reject an empty path and uppercase hex (X1 and X2).
3. **Host coverage.** The driver reads the target OS from rustc and extracts the names guarded by the macOS configuration from the original tests. It requires those cases in both binaries on macOS and records each as skipped on other targets. See `target_os`, `platform_cases`, `stock` and `integrated` in evidence.json. All five passed here, including both Swift tests. The Linux audit ran the three portable cases.
7. **Mixed binary controls.** A scratch copy of the bindings records completed K calls from the original test executable. The check also omits `ad_error` and requires the null and empty input case to fail. The independent probe still omits each entry in turn.

The mutation samples for host and file refused all 49 changes. The vendored files match base 006 and the delivery sources. The Rust host retains ABI storage, session lifetimes and dependency operations. Both rows remain on rung 2.
