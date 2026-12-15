# Audit response for game/collide

### F2. Signed-zero min and max

The auditor’s two Linux rows first failed at vector 100 against the old K. The independent `oracle/ties.rs` probe now measures both operand orders for each operation. Its four sign bits configure the scratch join and the four platform-dependent reference bytes. No architecture string selects a program. The fresh Rust harvest still has to match every word. On the local Mac a separate Wasm replay supplied the two audited Linux rows and corresponding sign mask 5. `test_co_zero_policies` covers the reported x86-64 and arm64 choices, equal signs, and the distinction between signed zeros and NaN classes.

### F3 and F4. M11 and M10

`test_co_separating_tie` uses the exact two unit spheres, center bits `0x3fffffffff800000` and motion bits `0xc00ffff000400040` from the audit. It checks the miss at equality and a hit one representable step deeper. `test_co_pair_output_size` holds the other loans valid and checks lengths 7, 8 and 9. `test_co_wide_loans` covers both lengths, the last valid and first invalid lane and an index above u32. The ordinary gate also seeds these changed conditions in `oracle/mutations.tsv`.

### F7. Contact order

`co_contacts` decorates the one-bit phase with the original row ordinal, heap-sorts the loan and restores the phase before validation. The pair order is stable in O(n log n) time with constant auxiliary space. The seeded phase order remains distinct. `test_co_contact_heap` covers both orders and short buffers. `test_co_contact_keys` checks ties on the first key, equal phases and invalid phase refusal without overwriting the preceding encoded row. `oracle/contact_order.rs` compared all 65,536 rows of a reverse-ordered input with eight transitions per key to the public Rust constructor. The Rust Data reader, schema migration and typed collection remain partial.

### F5. Shared base

All vendored base files now come from published snapshot 006, including the decimal records used by the number module. The check verifies every byte against the latest snapshot in a checkout. Detached mutation copies check a committed hash manifest. The check prints the matching version and refuses drift.

### F7. Host counts and adapter bypass

`oracle/adapter/run.py` runs the original local suite and compares its measured pass and ignore counts with the K overlay. No host count is pinned. Bypassing `co_pair` caused 36 Rust tests to fail. The control requires an actual test failure and restores the source before running the unchanged suites. Compile failures do not qualify.

### Reproduction and scope

The archived run used Laser `9d7587d8` and `rustc 1.100.1 (20ddd0171 2026-11-25)` on macOS arm64. All 344 differential vectors and 30 private cases passed on optimized native, sanitizer, Pilot and Wasm. The gate detected all 63 fixed changes. The K overlay passed 91 default local tests and 116 in `exact-game-rigid-source`. The full [evidence](evidence.json) includes the commands, tool identities, counts and negative control.

Run `./check.sh` as described in the [README](README.md). Cargo artifact paths come from its JSON messages. K builds with `RUST_TREE` unset. Without `wasm-ld` the check reports the unavailable Laser link and keeps the native checks. This run did not exercise Linux x86-64.

The [mutation sample](oracle/kmutate.tsv) covered all 10 implementation files. Of 400 seeded changes, the initial replay refused 384. Added tests cover 6 and the other 10 have [equivalence arguments](mutation-survivors.tsv). The [coverage table](coverage.csv) retains the named host work and all test files remain replayed.
