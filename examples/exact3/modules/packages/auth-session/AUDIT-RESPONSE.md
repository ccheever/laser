# Independent audit response for auth-session

## F1. The snapshot gate stopped the check

I reproduced `base differs from 007: schema/vendor/base/toml/reader.lsrk` in the integration archive. I refreshed the peer sources and nested base copies. A comparison against the integration Git index verified 326 vendored K files, including 36 base copies. The snapshot gate in `oracle/run.py` compares each file with the newest published snapshot before integration or standalone testing. The TOML reader stays outside the joined package.

## F2. The adapter could discard a successful return

The separate test executable checks all 19 package exports. Its clean run must pass. `SKIP_ENTRY` returns an error before the call. `WRONG_ENTRY` preserves the K call and its buffer writes, then returns a different successful value. Each trial must exit through the Rust test harness with a failed assertion or panic and the matching binding marker. A timeout, a missing marker and an unexpected success all fail the driver. The two refusal lists in `evidence.json` identify each tested entry.

The first wrong-result trial on `au_double` passed because the tests ignored the changed URL length. `double_callback_bytes` now checks the entire reducer URL against the harvested answer. The listener probes exercise the TCP tests. Changing retry to finish bounds the probe even when the listener would otherwise wait for another request.

## F3. Four missing replay distinctions

I reproduced all four survivors in the previous Wasm replay. The targeted stage in `./check.sh` now changes each expression separately and requires a failed K assertion.

- A3 compares truncated sequences before ASCII, including `%E2%82A`, with short and complete sequences. Rust emits one replacement followed by A.
- A4 checks DEL in the authority and adjacent accepted and refused characters.
- A9 uses `test_au_accept_identity` to compare matching and differing IDs on accept and ID-sensitive operations.
- A10 keeps literal and escaped equals signs in values, including `state=s=t` and fields after a separator.

A8 is equivalent. A one-byte grant suffix other than slash cannot equal a path starting with slash. The exact match path runs before both checks. The grant vectors include bare, slash and non-slash suffixes. See `mutation-survivors.tsv` for the comparison and the earlier quote writer equivalence. I applied both separately to the new Wasm replay and verified that both still pass. In a separate control, replacing the changed debug writer helper with a zero return failed `laser_test_au_debug`.

## Capacity

The previous writer refused an exact-size redirect buffer. `test_au_exact_redirect_capacity` failed on Wasm with that implementation. Valid unescaped UTF-8 remains intact and every replacement consumes at least one percent escape. The decoded values fit in the original URL byte count. The test exercises a one-byte shortage and exact capacity with a malformed escaped byte.

JSON and debug output now pass through bounded scalar-aligned chunks. K writes framing and escaping across both payloads. The private K checks compare chunked and contiguous bytes. The Rust tests compare decoded fields and Debug strings across multiple chunks, including an emoji split point, controls and a nested loopback error. These changes remove the inferred threefold redirect and sixfold message allocation limits. No multi-gigabyte allocation was attempted.

## Coverage and reproduction

Run `./check.sh k-only`, `./check.sh` and `./check.sh bench` with the environment described in the README. The adapter retains the caller-selected generic serde traits named in `coverage.csv`. The serializer, associated error type and borrowing lifetime are outside the K interface. The standalone probe in `repro/serde.lsrk` still fails to compile on Update 7. The library stays partial. Host projections and external effects are also listed in the table. Results here are for Linux. The reviewer's Darwin native linker failure remains unverified on this host.

## Verification totals

Linux passed 189 tests per backend, including 166 harvested vectors. Rust and the adapter agreed on 11,112,064 generated comparisons. The package passed 8 original tests and the registry passed 41 with 23 ignored. The targeted checks refused 44 edits. The sample records show 120 refusals in 120 trials. Each of the 19 early errors and 19 wrong successful results caused a test failure. All three samples ran on Update 7. The previous quote writer equality change and the separate A8 review mutation are explained in mutation-survivors.tsv.
