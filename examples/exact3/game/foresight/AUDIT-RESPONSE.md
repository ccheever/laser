# Audit response for game/foresight

### F1. Negative-zero shake and M5

The first new Rust vector failed at replay index 1 before changing K. It captures the reported pose with all three translations equal to negative zero, two frames, negative-zero shake and gain 0.5. The reference gives positive-zero x and y on frame zero and negative-zero x and y on frame one. `fs_trigger` now writes shake only when strictly positive. The gain clamp still preserves negative zero. The loan test no longer asserts a wrong amplitude. `fs_zero_frame` compares both frames, including z and the bus gain, with Rust. Additional cases exercise both zero signs and NaNs. The fixed mutation list reintroduces the old comparison and must fail. The mutation search also exposed gaps in `test_fs_order_edges` and `test_fs_resume_edges`. They now check asymmetric loans, invalid cursors and slots, and successful input consumption.

### F6. Generated PNG and EX3M inputs

`oracle/generated.rs` feeds the public unmodified Rust functions and the generated native K bindings through the same result conversion as the adapter. It compares complete values or complete refusal variants and fields. Inputs include missing, repeated, reordered and truncated chunks, invalid CRCs, malformed lengths, magic and versions, mismatched identities, zero dimensions and payloads on both sides of the size cap. On the first mismatch it reports the seed, case and generator state and saves the input bytes. The generator ran inside `./check.sh`.

| Operation | Compared | Accepted | Refused |
|---|---:|---:|---:|
| decode | 1,000,000 | 251,216 | 748,784 |
| inject | 1,000,000 | 531,249 | 468,751 |
| encode | 1,000,000 | 999,999 | 1 |


### F5. Shared base

All vendored base files now come from published snapshot 006, including the decimal records used by the number module. The check verifies every byte against the latest snapshot in a checkout. Detached mutation copies check a committed hash manifest. The check prints the matching version and refuses drift.

### F7. Host counts and adapter bypass

`oracle/adapter/run.py` runs the original local suite and compares its measured pass and ignore counts with the K overlay. No host count is pinned. Bypassing `fs_sample_frame` caused 1 Rust test to fail. The control requires an actual test failure and restores the source before running the unchanged suites. Compile failures do not qualify.

### Reproduction and scope

The archived run used Laser `9d7587d8` and `rustc 1.100.1 (20ddd0171 2026-11-25)` on macOS arm64. All 103 differential vectors and 11 private cases passed on optimized native, sanitizer, Pilot and Wasm. The gate detected all 35 fixed changes. The K overlay passed 11 default local tests and 7 in `chronobounce`. The full [evidence](evidence.json) includes the commands, tool identities, counts and negative control.

Run `./check.sh` as described in the [README](README.md). Cargo artifact paths come from its JSON messages. K builds with `RUST_TREE` unset. Without `wasm-ld` the check reports the unavailable Laser link and keeps the native checks. This run did not exercise Linux x86-64.

The [mutation sample](oracle/kmutate.tsv) covered all 4 implementation files. Of 160 seeded changes, the initial replay refused 151. Added tests cover 4 and the other 5 have [equivalence arguments](mutation-survivors.tsv). The [coverage table](coverage.csv) retains the named host work and all test files remain replayed.
