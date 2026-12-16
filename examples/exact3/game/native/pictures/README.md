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

Use the pinned rustc and export K_PIN and EXACT3_PIN. Cargo runs offline and locked. The default check writes evidence.json under `$CARGO_TARGET_DIR/tiny/pictures`. The committed file is the recorded run. The shared driver is in game/web/store/oracle. Use `./check.sh build` for the main K library without a Rust tree. The benchmark writes bench.txt in the same target directory. Round zero warms up. The rotating controls and K run share one RSS peak.

51 tests passed on each of optimized native, ASan/UBSan, Pilot and Wasm. Lean approved 33 of 72 sites, leaving 39 residual checks. The driver rejected 7 directed Wasm edits.

The native adapter controls cover 3 entries in oracle/entries.txt. The generator instruments calls in the local adapter sources and checks the list against that manifest. Each control build contains isolated alternatives selected one at a time in fresh processes. Perturbing the K result must change the comparison. Replacing the perturbed output with the Rust answer must then pass output comparison and fail that sensitivity requirement. These counts exclude calls wholly owned by upstream dependencies.

The separate seed 1 sweeps rejected 23 of 24 mutations. See oracle/mutation-inputs.json for the pin, inputs and counts. Set TINY_DRIVER to the absolute path of game/web/store/oracle/run.py under examples/exact3 and export it. From this directory repeat the main sweep with `kmutate pictures.lsrk --root . --run './check.sh native-mutant' --seed 1 --max 8`. See mutation-survivors.tsv for equivalent edits. The auxiliary sweeps use trace.lsrk and window.lsrk as described in research.md.

Scaffolding includes 38 local Rust adapter lines, 428 other harness and benchmark lines, 382 K test and vector lines, and 8 shell lines. The shared harness adds 447 lines counted once under game/web/store. These and generated bindings are excluded from implementation counts.
