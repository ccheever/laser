# Audit response for media

## F1 · Detecting a Rust native implementation

The old negative control could fail in the reducer alone. The shared driver now runs the original tests with only the required native bindings disabled, then with every K binding disabled. Both runs must report failed tests and a skipped K entry. The enabled run must match the original suite by test name and call all 9 required native entries. The required list is fixed independently of the adapter. The observed calls and both negative controls are in evidence.json under rung3.

I repeated the replacement experiment in a scratch copy when adding the guard. Copying the original Rust native.rs over oracle/adapter/native.rs made check.sh exit nonzero with the following diagnostic.

~~~text
AssertionError: media: original tests accepted K bypass (native)
~~~

With the adapter enabled, 8 package tests and 41 registry tests passed. The registry ignored 23 tests. A runtime call shows that an entry ran. The replay and generated comparisons cover additional paths.

## F4 · Remaining Rust work

Rust Debug renders MediaError details passed to med_message. The native row is partial and names the host filesystem, clock, entropy, capture and Door operations. The lib.rs row names the remaining generic serde derives. The comparison matched 54 debug probes, including 26 panic results. The optimized generator checks wrapping counters. The audit's M1 through M3 were already refused.

The retained media native mutation run overlapped the compiler transition from 91ed8193 to 335a4d45. The raw data cannot assign a binary to each edit. Both pins appear in the provenance table.

## Reproduction and evidence

The archive runs used compiler 3214567e49a7c269f30b969994aa3e2fde1541a2 and Base snapshot 007. The K-only build ran with RUST_TREE and EXACT3_BASE unset. The full check verified 736 Lean-approved sites and retained 264 runtime checks. All 125 cases passed on native O3, ASan/UBSan, Pilot and wasm32. Both Laser test files required a complete version 2 report. All 54 named faults failed their selected tests.

The discovery logs cover 207 edits with 194 refusals, 0 timeouts and 13 initial survivors. See oracle/kmutate.tsv for raw outcomes, oracle/mutation-pins.tsv for file hashes and pins, oracle/resolutions.tsv for regressions and mutation-survivors.tsv for equivalent changes. Unchanged files retain their earlier results. The runtime counts, hashes and benchmarks were regenerated. See README.md for commands and research.md for measurements.
