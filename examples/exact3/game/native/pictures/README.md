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
