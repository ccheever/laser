# Audit response for game/steer

### Steering-specific checks

The audit confirmed the steering results and identified F5 and F7 here. The shared shader expander is now byte-identical to its provider, including the bounds-checked dynamic token comparison. The generated K definitions are committed and compared with expansion when the linker is available. `test_st_school_cancellation` additionally checks the heading cutoff, the next binary64 value above it and cancellation back to the original heading. The fixed suite mutates both decisions. The native and Wasm digest examples agree after 600 ticks.

The standalone join includes five generated math helpers from the provider. Steering does not call those helpers. The provider expander reproduces the committed definitions byte for byte. A separate [generated-file sample](oracle/generated-mutations.tsv) refused 40 changes using `./check.sh wasm-replay && ./check.sh build` in each copy. These are integrity checks and are excluded from the implementation totals below.

### F5. Shared base

All vendored base files now come from published snapshot 006, including the decimal records used by the number module. The check verifies every byte against the latest snapshot in a checkout. Detached mutation copies check a committed hash manifest. The check prints the matching version and refuses drift.

### F7. Host counts and adapter bypass

`oracle/adapter/run.py` runs the original local suite and compares its measured pass and ignore counts with the K overlay. No host count is pinned. Bypassing `st_direct` caused 14 Rust tests to fail. The control requires an actual test failure and restores the source before running the unchanged suites. Compile failures do not qualify.

### Reproduction and scope

The archived run used Laser `9d7587d8` and `rustc 1.100.1 (20ddd0171 2026-11-25)` on macOS arm64. All 229 differential vectors and 22 private cases passed on optimized native, sanitizer, Pilot and Wasm. The gate detected all 41 fixed changes. The K overlay passed 65 default local tests and 25 in `exact-game-lantern-field`. The full [evidence](evidence.json) includes the commands, tool identities, counts and negative control.

Run `./check.sh` as described in the [README](README.md). Cargo artifact paths come from its JSON messages. K builds with `RUST_TREE` unset. Without `wasm-ld` the check reports the unavailable Laser link and keeps the native checks. This run did not exercise Linux x86-64.

The [mutation sample](oracle/kmutate.tsv) covered all 8 implementation files. Of 320 seeded changes, the initial replay refused 313. Added tests cover 2 and the other 5 have [equivalence arguments](mutation-survivors.tsv). The [coverage table](coverage.csv) retains the named host work and all test files remain replayed.
