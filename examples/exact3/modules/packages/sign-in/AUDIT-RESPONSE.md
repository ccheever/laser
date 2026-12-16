# Audit response for sign-in

## F1 · Detecting a Rust native implementation

The old negative control could fail in the reducer alone. The shared driver now runs the original tests with only the required native bindings disabled, then with every K binding disabled. Both runs must report failed tests and a skipped K entry. The enabled run must match the original suite by test name and call all 8 required native entries. The required list is fixed independently of the adapter. The observed calls and both negative controls are in evidence.json under rung3.

I repeated the replacement experiment in a scratch copy when adding the guard. Copying the original Rust native.rs over oracle/adapter/native.rs made check.sh exit nonzero with the following diagnostic.

~~~text
AssertionError: sign-in: original tests accepted K bypass (native)
~~~

With the adapter enabled, 5 package tests and 41 registry tests passed. The registry ignored 23 tests. A runtime call shows that an entry ran. The replay and generated comparisons cover additional paths.

## F5 · Long revoked IDs

Before changing the representation I added a replay of 127 through 300 repeated bytes to the audited implementation in scratch. The seven-bit length shift in M5 failed with "Error: laser_test_long_user". Restoring the eight-bit shift passed. The new representation has no length prefix. test_long_user checks exact hits, shorter misses and removal. A named fault truncates traversal to seven length bits. The native comparison also checks IDs of 127, 128, 129, 200, 255, 256, 300, 70000 bytes. The original M4 and M10 cases remain in test_origin and test_host_protocol.

## F2 · Revocation lookup and updates

K owns an in-place byte trie, including prefix sharing, suffix reservation and a free list. Each step searches at most 256 byte values. Insertions touch the missing suffix and erasures reclaim unused ancestors. Rust lends a growing word buffer. It doubles the loan on a short result. Grants still use the separate, read-only framed representation.

The generated example uses the adapter's storage.rs to compare 1,000,000 mixed operations with BTreeSet, including empty IDs, NULs, Unicode, duplicates and shared prefixes. test_root_user and test_revocation_bounds exercise the eight-word root, a short loan, invalid UTF-8, shared paths, clear and node reuse. Each scale run inserts the audit's zero-padded IDs into fresh storage and verifies every K lookup. The check bounds storage and checks results. Times are single observations on a shared host.

| IDs | Used u32 words | K insert ms | Rust insert ms |
|---:|---:|---:|---:|
| 1,000 | 4,504 | 0.069 | 0.083 |
| 10,000 | 44,500 | 0.596 | 0.973 |
| 40,000 | 177,832 | 2.268 | 4.441 |

An intermediate sweep exposed an untested exactly full root. test_root_user now requires the eight-word loan to accept an empty ID and reject a nonempty insertion. Changing the short-loan check to reject equality fails this case. The other preliminary survivor returns SHORT at the end of an output buffer, as documented for si_quote in mutation-survivors.tsv. After making erasure on a fresh trie a no-op, I swept the final implementation again. Its 40 seeded edits were all refused.

## F4 · Remaining Rust work

The partial native row names Rust Debug formatting of provider errors for DoorError::Custom. Rust binds the injected edge, typed values and Door calls. The lib.rs row names generic serde derives. The ignored Swift test still needs macOS.

## Reproduction and evidence

The archive runs used compiler 3214567e49a7c269f30b969994aa3e2fde1541a2 and Base snapshot 007. The K-only build ran with RUST_TREE and EXACT3_BASE unset. The full check verified 874 Lean-approved sites and retained 486 runtime checks. All 102 cases passed on native O3, ASan/UBSan, Pilot and wasm32. Both Laser test files required a complete version 2 report. All 42 named faults failed their selected tests.

The discovery logs cover 167 edits with 165 refusals, 0 timeouts and 2 initial survivors. See oracle/kmutate.tsv for raw outcomes, oracle/mutation-pins.tsv for file hashes and pins, oracle/resolutions.tsv for regressions and mutation-survivors.tsv for equivalent changes. Unchanged files retain their earlier results. The runtime counts, hashes and benchmarks were regenerated. See README.md for commands and research.md for measurements.
