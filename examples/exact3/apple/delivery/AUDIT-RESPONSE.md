# Apple delivery audit response

Run `./check.sh` with the pinned environment and Rust checkout. `./check.sh k` builds the committed K without that checkout.

1. **Shared comparator risk.** The replay now checks lengths and compares each byte in `ad_same`. `test_ad_different_bytes` checks equal bytes, both ends of the buffer and unequal lengths. The production checks still reject an empty path and uppercase hex (X1 and X2).
3. **Host coverage.** The driver reads the target OS from rustc and extracts the names guarded by the macOS configuration from the original tests. It requires those cases in both binaries on macOS and records each as skipped on other targets. See `target_os`, `platform_cases`, `stock` and `integrated` in evidence.json. All five passed here, including both Swift tests. The Linux audit ran the three portable cases.
7. **Mixed binary controls.** A scratch copy of the bindings records completed K calls from the original test executable. The check also omits `ad_error` and requires the null and empty input case to fail. The independent probe still omits each entry in turn.

The mutation samples for host and file refused all 49 changes. The vendored files match base 006 and the delivery sources. The Rust host retains ABI storage, session lifetimes and dependency operations. Both rows remain on rung 2.
