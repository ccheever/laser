# game/native/pictures in Laser K

No public declarations. The library is a documentation and unsafe-code policy boundary. The checks belong to Rust integration tests. Device windows, shader baking, readbacks and temporary directories stay with those tests.

## Interface

| Rust item | K counterpart or boundary | State and effects |
|---|---|---|
| No items | gnp_diff as a test-support operation | Caller holds both RGBA loans. K computes mismatch count, channel maximum, box and first difference. |
| Test schedules | gnp_fault | Test harness owns the device and clock. K chooses injections for the supplied schedule and phase. |
| Screen::renewal_due in window_loss | gn_vulkan_due | K evaluates deadlines from supplied elapsed times. Rust owns the window and loss state. |

## Reproduction

Set RUST_TREE to the pinned Exact3 root and use the coordinator environment for LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR and CARGO_TARGET_DIR. Run `./check.sh` or `./check.sh bench`. See coverage.csv for verified scope.

## Audit trail

Run from this directory with the pinned rustc and K_PIN and EXACT3_PIN exported. The shared driver in game/web/store/oracle uses offline locked Cargo. The default check writes evidence.json to `$CARGO_TARGET_DIR/tiny/pictures/`. The file here is the recorded run. Use `./check.sh build` for the standalone K builds without a Rust tree. The bench command writes bench.txt beside the new evidence. Round zero warms up. Each later round compares two Rust timings with one K timing and checks the sum. RSS is a combined peak.

22 cases passed on optimized native, ASan/UBSan, Pilot and Wasm. Lean approved 17 of 45 sites with 28 residual. The default check refused 7 directed Wasm edits. The separate seed 1 kmutate run refused 8 of 8 edits. See oracle/mutations.tsv for outcomes.

To repeat the separate campaign, set TINY_DRIVER to the absolute path of game/web/store/oracle/run.py under examples/exact3 and export it before running the command. The driver compares each temporary copy with the committed answers in Wasm.

`kmutate pictures.lsrk --root . --run './check.sh mutant' --seed 1 --max 8`

Scaffolding comprises 38 local Rust adapter lines, 152 other local harness and benchmark lines, 270 generated K vector lines and 4 check script lines. The shared runner, Wasm replay and timing loop add 271 lines counted once under game/web/store. These and generated ABI bindings receive no implementation credit.
