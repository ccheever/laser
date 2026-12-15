# Apple delivery audit response

Run `./check.sh` with the pinned environment and Rust checkout. `./check.sh k` builds the committed K without that checkout.

## Round two

**Finding 1, bypasses Q1X and Q1Y.** The ordinary open, open with prior and bootstrap now run in separate processes. The check links oracle/open.rs to the unmodified stock library and separately to the actual mixed adapter. That probe makes no direct K calls. For each route the mixed process must complete ad_open. This detects Q1Y. A second run substitutes a default result for that call and must change the public error bytes after removing the diagnostic markers. This detects Q1X even when the call still runs. The original null and empty input test must also fail with ad_open omitted.

The stock executable saves the exact lengths and bytes of its errors. The mixed executable compares each result in order for one million generated inputs per route and verifies end of file. See `open_comparisons`, the individual `integration_entries` and the commands in evidence.json. The malformed-input probe cannot create a store. The original tests exercise successful opens.

**Finding 3, platform coverage.** The two Swift cases remain macOS-only. Each target reports its own results under `platform_cases`. The round-two Linux audit observed all three portable cases.

## Round one

1. **Shared comparator risk.** The replay now checks lengths and compares each byte in `ad_same`. `test_ad_different_bytes` checks equal bytes, both ends of the buffer and unequal lengths. The production checks still reject an empty path and uppercase hex (X1 and X2).
3. **Host coverage.** The driver reads the target OS from rustc and extracts the names guarded by the macOS configuration from the original tests. It requires those cases in both binaries on macOS and records each as skipped on other targets. See `target_os`, `platform_cases`, `stock` and `integrated` in evidence.json. All five passed here, including both Swift tests. The Linux audit ran the three portable cases.
7. **Mixed binary controls.** A scratch copy of the bindings records completed K calls from the original test executable. The check also omits `ad_error` and requires the null and empty input case to fail. The independent probe still omits each entry in turn.

The mutation samples for host and file refused all 49 changes. The vendored files match base 006 and the delivery sources. The Rust host retains ABI storage, session lifetimes and dependency operations. Both rows remain on rung 2.
