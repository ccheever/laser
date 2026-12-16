# Audit response for device

## F1 · Detecting a Rust native implementation

The old negative control could fail in the reducer alone. The shared driver now runs the original tests with only the required native bindings disabled, then with every K binding disabled. Both runs must report failed tests and a skipped K entry. The enabled run must match the original suite by test name and call all 9 required native entries. The required list is fixed independently of the adapter. The observed calls and both negative controls are in evidence.json under rung3.

I repeated the replacement experiment in a scratch copy when adding the guard. Copying the original Rust native.rs over oracle/adapter/native.rs made check.sh exit nonzero with the following diagnostic.

~~~text
AssertionError: device: original tests accepted K bypass (native)
~~~

With the adapter enabled, 11 package tests and 41 registry tests passed. The registry ignored 23 tests. A runtime call shows that an entry ran. The replay and generated comparisons cover additional paths.

## F3 · Reply lifetime

dev_publish now assigns dense slots in K. On removal it retargets the last live handle to the gap. Rust moves the opaque value with swap_remove. Duplicate publications update a slot in place. test_take_once checks replacement, exhaustion, missing IDs, relocation and reuse. The generated comparison calls the same storage.rs functions as the adapter and checks the length and taken values against BTreeMap. Over 200,000 operations on 50 IDs it peaked at 38 replies, used 144 map words of capacity and ended with 0 live replies after draining. Allocated capacity can remain at its high-water mark. The original suite does not reach dev_publish, so its evidence is rung 2.

## M8 and other device mutations

test_suspended poisons both destination words before copying and checks the final ID and action. The shortened batch copy must fail in the replay. test_retry_request checks denied admission, retry after a short queue and an empty batch. These cover all three newly observed discovery survivors. The existing queue, reset and reachability tests cover M6, M7 and M9.

## F4 · Remaining Rust work

Rust Debug renders the pending HostReply pair. The native row is partial. Rust also binds Door and device operations, lends buffers and holds typed replies. The lib.rs row names the generic serde derives.

## Reproduction and evidence

The archive runs used compiler 3214567e49a7c269f30b969994aa3e2fde1541a2 and Base snapshot 007. The K-only build ran with RUST_TREE and EXACT3_BASE unset. The full check verified 762 Lean-approved sites and retained 487 runtime checks. All 72 cases passed on native O3, ASan/UBSan, Pilot and wasm32. Both Laser test files required a complete version 2 report. All 42 named faults failed their selected tests.

The discovery logs cover 207 edits with 197 refusals, 1 timeouts and 9 initial survivors. See oracle/kmutate.tsv for raw outcomes, oracle/mutation-pins.tsv for file hashes and pins, oracle/resolutions.tsv for regressions and mutation-survivors.tsv for equivalent changes. Unchanged files retain their earlier results. The runtime counts, hashes and benchmarks were regenerated. See README.md for commands and research.md for measurements.
