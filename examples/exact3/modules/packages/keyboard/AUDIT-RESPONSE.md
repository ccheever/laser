# Independent audit response for keyboard

## F1. The snapshot gate stopped the check

I reproduced `base differs from 007: schema/vendor/base/toml/reader.lsrk` in the integration archive. I refreshed the peer sources and nested base copies. A comparison against the integration Git index verified 226 vendored K files, including 25 base copies. The snapshot gate in `oracle/run.py` compares each file with the newest published snapshot before integration or standalone testing. The TOML reader stays outside the joined package.

## F2. The adapter could discard a successful return

The separate test executable checks all 11 package exports. Its clean run must pass. `SKIP_ENTRY` returns an error before the call. `WRONG_ENTRY` preserves the K call and its buffer writes, then returns a different successful value. Each trial must exit through the Rust test harness with a failed assertion or panic and the matching binding marker. A timeout, a missing marker and an unexpected success all fail the driver. The two refusal lists in `evidence.json` identify each tested entry.

The usual dismiss declaration has no resources. The first wake probe that changed only a nonempty answer failed the check with `undetected WRONG_ENTRY kb_wake`. The shared fixture in `oracle/queue.rs` adds a resource to a test declaration, holds it for one owner, queues a second owner and releases the first. Stock Rust and the adapted harvest must resume the same pending ID exactly once with a null reply and no remaining calls. The keyboard wake probe turns that real wake into an empty result. This exercises the consumer without continually creating work. The clean control includes the unclaimed reply and queue size tests in `oracle/audit.rs`.

## F3. Keyboard replay

The reviewer reported no keyboard survivor. The fixed and private K tests still cover decimal width, slot capacity and movement, dismissal, duration and destroyed sessions. All three K sources, replay vectors and private tests are unchanged. Their seed 1 results retain the Update 6 pin from `72263197da`.

## Coverage and reproduction

Run `./check.sh k-only`, `./check.sh` and `./check.sh bench` with the environment described in the README. The adapter retains the caller-selected generic serde traits named in `coverage.csv`. The serializer, associated error type and borrowing lifetime are outside the K interface. The standalone probe in `repro/serde.lsrk` still fails to compile on Update 7. The library stays partial. Host projections and external effects are also listed in the table. Results here are for Linux. The reviewer's Darwin native linker failure remains unverified on this host.

## Verification totals

Linux passed 50 tests per backend, including 38 harvested vectors. Rust and the adapter agreed on 2,000,000 generated comparisons. The package passed 8 original tests and the registry passed 41 with 23 ignored. The targeted checks refused 19 edits. The sample records show 120 refusals in 120 trials. Each of the 11 early errors and 11 wrong successful results caused a test failure. The K implementation, replay and joined kernel are unchanged. The three samples retain their Update 6 pin. The new contention test runs in the Rust harvest and binding probes.
