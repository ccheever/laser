# Independent audit response for local-auth

## F1. The snapshot gate stopped the check

I reproduced `base differs from 007: schema/vendor/base/toml/reader.lsrk` in the integration archive. I refreshed the peer sources and nested base copies. A comparison against the integration Git index verified 252 vendored K files, including 34 base copies. The snapshot gate in `oracle/run.py` compares each file with the newest published snapshot before integration or standalone testing. The TOML reader stays outside the joined package.

## F2. The adapter could discard a successful return

The separate test executable checks all 15 package exports. Its clean run must pass. `SKIP_ENTRY` returns an error before the call. `WRONG_ENTRY` preserves the K call and its buffer writes, then returns a different successful value. Each trial must exit through the Rust test harness with a failed assertion or panic and the matching binding marker. A timeout, a missing marker and an unexpected success all fail the driver. The two refusal lists in `evidence.json` identify each tested entry.

I seeded the reviewer's implementation of `LocalAuthCapabilities::evaluate` in a scratch copy. It called K, discarded the answer and evaluated the protection rule in Rust. All 15 skip trials still produced failures. When the driver changed the successful answer, the seeded binary passed all seven of its tests. The driver exited 1 with `undetected WRONG_ENTRY la_capable`. The service probe now returns a terminal error to avoid generating an endless sequence of prompt requests. New public tests compare the precise capability field and unbound error message, since changing those two values originally escaped the adapter tests.

## F3. Replay missed the final scalar and a queued capability request

I verified that the previous Wasm suite accepted both L5 and L1. Rust now supplies single-character blank and nonblank reasons, whitespace before and after a letter, and a multibyte letter. The K test `test_la_queued_capability` checks queued and admitted capability requests with the same counter. The ordinary door cannot queue this operation. Both faults run in the targeted mutation stage.

## Capacity

The earlier adapter multiplied the entire biometry length by six before allocating. Each K call now quotes a bounded scalar-aligned piece. K emits the outer delimiters only at the boundaries. `test_la_reply_chunks` compares three pieces with a complete write. `streamed_reply` covers a multibyte boundary and repeated escaping. This removes the inferred 715 MB expansion threshold. The tests use smaller inputs and synthetic lengths.

## Coverage and reproduction

Run `./check.sh k-only`, `./check.sh` and `./check.sh bench` with the environment described in the README. The adapter retains the caller-selected generic serde traits named in `coverage.csv`. The serializer, associated error type and borrowing lifetime are outside the K interface. The standalone probe in `repro/serde.lsrk` still fails to compile on Update 7. The library stays partial. Host projections and external effects are also listed in the table. Results here are for Linux. The reviewer's Darwin native linker failure remains unverified on this host.

## Verification totals

Linux passed 91 tests per backend, including 76 harvested vectors. Rust and the adapter agreed on 5,112,064 generated comparisons. The package passed 3 original tests and the registry passed 41 with 23 ignored. The targeted checks refused 23 edits. The sample records show 120 refusals in 120 trials. Each of the 15 early errors and 15 wrong successful results caused a test failure. The native reason checks and schema writer changed. The sample for lib.lsrk retains its Update 6 pin. The additional reason cases reach the same zero-to-one increment already checked there.
