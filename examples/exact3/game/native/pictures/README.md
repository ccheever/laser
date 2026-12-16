# game/native/pictures in Laser K

No public declarations. The library is a documentation and unsafe-code policy boundary. The checks belong to Rust integration tests. Device windows, shader baking, readbacks and temporary directories stay with those tests.

## Interface

| Rust item | K counterpart or boundary | State and effects |
|---|---|---|
| No items | gnp_diff as a test-support operation | Caller holds both RGBA loans. K computes mismatch count, channel maximum, box and first difference. |
| Invocation directory | gnp_directory | K formats the name. Rust supplies the process ID and temporary root. |
| Test schedules | gnp_fault | Test harness owns the device and clock. K chooses injections for the supplied schedule and phase. |
| Screen::renewal_due in window_loss | gn_vulkan_due | K evaluates deadlines from supplied elapsed times. Rust owns the window and loss state. |

## Reproduction

Set RUST_TREE to the pinned Exact3 root and use the coordinator environment for LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR and CARGO_TARGET_DIR. Run `./check.sh` or `./check.sh bench`. See coverage.csv for verified scope.

## Audit trail

Use the pinned rustc and export K_PIN and EXACT3_PIN. Cargo runs offline and locked. The default check writes evidence.json under `$CARGO_TARGET_DIR/tiny/pictures`. Use `./check.sh build` for the main K library without a Rust tree. The benchmark writes bench.txt in the same target directory. Round zero warms up. The rotating controls and K run share one RSS peak.

55 K cases passed on each of optimized native, ASan/UBSan, Pilot and Wasm (22 vectors and 3 trace and 26 window and 4 directory). Lean approved 42 of 93 sites, leaving 51 residual checks. The check rejected 7 directed Wasm edits.

The native sensitivity check verified 3 controls in oracle/entries.txt. Each generated control binary selects a single change per process. Perturbing the K result must change the comparison. The Rust substitute must restore agreement. This measures the listed local sites and excludes upstream implementation calls.

The separate seed 1 sweeps rejected 31 of 32 mutations. See AUDIT-RESPONSE.md for the verified inputs and test categories. The shared driver is in game/web/store/oracle. To repeat the main sweep, export TINY_DRIVER as the absolute path of that run.py. Use `kmutate pictures.lsrk --root . --fast './check.sh mutant' --run './check.sh native-mutant' --max 8 --seed 1 --jobs 1`. See mutation-survivors.tsv for equivalent edits. For directory.lsrk the two commands are `python3 -B oracle/directory.py fast` and `python3 -B oracle/directory.py test`. See research.md for trace and window.

Scaffolding includes 88 local Rust adapter lines, 534 other harness and benchmark lines, 425 K test and vector lines, and 11 shell lines. The shared harness adds 527 lines counted once under game/web/store. These and generated bindings are excluded from implementation counts.
